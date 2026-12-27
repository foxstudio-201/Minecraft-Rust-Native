//! Windows x64 OpenAL playback for the two bounded local water SFX.
//! No music, download, arbitrary library search, or system volume change.
//! The original local 26.4.1 launcher manifest and native JAR are pinned by
//! independently measured hashes. Only their exact OpenAL DLL is loaded.
//! The caller owns event selection, original RNG, game category/mute, and
//! camera/player coordinates. This does not reproduce the full sound engine.
#![cfg(all(target_os = "windows", target_arch = "x86_64"))]

use crate::water_sound::PcmSound;
use sha1::{Digest, Sha1};
use sha2::Sha256;
use std::{
    ffi::{c_char, c_void},
    fs::{self, File, OpenOptions},
    io::{Cursor, Read, Write},
    marker::PhantomData,
    os::windows::{ffi::OsStrExt, fs::{MetadataExt, OpenOptionsExt}},
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::{
    Foundation::{FreeLibrary, HMODULE},
    System::LibraryLoader::{
        GetModuleFileNameW, GetProcAddress, LoadLibraryExW,
        LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
    },
};

const MANIFEST_SHA256: &str = "357E97FCEA9159AE972397C8DCC6936B54725A203F9058F92CFF145F87B4FCF2";
const NATIVE_NAME: &str = "org.lwjgl:lwjgl-openal:3.4.3-mojang:natives-windows";
const NATIVE_PATH: &str = "org/lwjgl/lwjgl-openal/3.4.3-mojang/lwjgl-openal-3.4.3-mojang-natives-windows.jar";
const NATIVE_SHA1: &str = "28CC07FEC82A4A9E54D93FB250C3B1EAE1746E72";
const NATIVE_SHA256: &str = "2573A5BE40F860EAF4FF6B1B154171D755B22800F699C1DADCA242D095E14E75";
const NATIVE_SIZE: usize = 1_005_351;
const DLL_ENTRY: &str = "windows/x64/org/lwjgl/openal/OpenAL.dll";
const DLL_SHA256: &str = "D0181143A9C3E7F75BF7635D8C0C1B06A7345E0B6D580E2CA5CD7DD01E79467B";
const DLL_SIZE: usize = 2_026_488;
const SHARE_READ: u32 = 1;
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
const MAX_ACTIVE_SOURCES: usize = 64;
static TEMP_SERIAL: AtomicU64 = AtomicU64::new(0);

fn checked_absolute(path: &Path) -> Result<PathBuf, String> {
    if !path.is_absolute() || path.components().any(|p| matches!(p,
        std::path::Component::ParentDir | std::path::Component::CurDir))
    {
        return Err(format!("Unsafe local OpenAL path: {}", path.display()));
    }
    for ancestor in path.ancestors().filter(|p| !p.as_os_str().is_empty()) {
        let metadata = fs::symlink_metadata(ancestor).map_err(|e| format!("{}: {e}", ancestor.display()))?;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(format!("OpenAL path has a reparse point: {}", ancestor.display()));
        }
    }
    let canonical = fs::canonicalize(path).map_err(|e| e.to_string())?;
    if !canonical.is_absolute() {
        return Err("OpenAL path is not fully absolute".into());
    }
    Ok(canonical)
}

fn read_locked(path: &Path, max: usize) -> Result<Vec<u8>, String> {
    let p = checked_absolute(path)?;
    let file = OpenOptions::new().read(true).share_mode(SHARE_READ).open(&p)
        .map_err(|e| format!("{}: {e}", p.display()))?;
    let metadata = file.metadata().map_err(|e| e.to_string())?;
    if !metadata.is_file() || metadata.len() > max as u64 {
        return Err(format!("Invalid local OpenAL file size/type: {}", p.display()));
    }
    let mut bytes = Vec::new();
    file.take(max as u64 + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() > max {
        return Err("Local OpenAL file exceeds bounded length".into());
    }
    Ok(bytes)
}

fn sha256(bytes: &[u8]) -> String { format!("{:X}", Sha256::digest(bytes)) }

fn original_dll(shared: &Path) -> Result<Vec<u8>, String> {
    let shared = checked_absolute(shared)?;
    let manifest = read_locked(&shared.join("versions").join("26.4.1").join("26.4.1.json"), 2_000_000)?;
    if sha256(&manifest) != MANIFEST_SHA256 {
        return Err("Local 26.4.1 version manifest SHA256 mismatch".into());
    }
    let manifest: serde_json::Value = serde_json::from_slice(&manifest).map_err(|e| e.to_string())?;
    if manifest["id"].as_str() != Some("26.4.1") {
        return Err("Wrong local version manifest id".into());
    }
    let libraries = manifest["libraries"].as_array().ok_or("Missing original libraries")?;
    let matches: Vec<_> = libraries.iter().filter(|l| l["name"].as_str() == Some(NATIVE_NAME)).collect();
    if matches.len() != 1 {
        return Err("Exact local OpenAL native classifier absent or duplicated".into());
    }
    let entry = matches[0];
    let artifact = &entry["downloads"]["artifact"];
    if artifact["path"].as_str() != Some(NATIVE_PATH)
        || !artifact["sha1"].as_str().is_some_and(|s| s.eq_ignore_ascii_case(NATIVE_SHA1))
        || artifact["size"].as_u64() != Some(NATIVE_SIZE as u64)
        || !entry["rules"].as_array().is_some_and(|rules| rules.len() == 1
            && rules[0]["action"].as_str() == Some("allow")
            && rules[0]["os"]["name"].as_str() == Some("windows"))
    {
        return Err("Original OpenAL native classifier metadata mismatch".into());
    }
    let jar = read_locked(&shared.join("libraries").join(NATIVE_PATH.replace('/', "\\")), NATIVE_SIZE)?;
    if jar.len() != NATIVE_SIZE || sha256(&jar) != NATIVE_SHA256
        || format!("{:X}", Sha1::digest(&jar)) != NATIVE_SHA1
    {
        return Err("Original local OpenAL native JAR hash/size mismatch".into());
    }
    let mut archive = zip::ZipArchive::new(Cursor::new(jar)).map_err(|e| e.to_string())?;
    let count = (0..archive.len()).filter(|&i| archive.by_index(i).is_ok_and(|e| e.name() == DLL_ENTRY)).count();
    if count != 1 { return Err("Original exact OpenAL entry absent or duplicated".into()); }
    let entry = archive.by_name(DLL_ENTRY).map_err(|e| e.to_string())?;
    if !entry.is_file() || entry.size() != DLL_SIZE as u64 {
        return Err("Original OpenAL DLL entry size/type mismatch".into());
    }
    let mut dll = Vec::with_capacity(DLL_SIZE);
    entry.take(DLL_SIZE as u64 + 1).read_to_end(&mut dll).map_err(|e| e.to_string())?;
    if dll.len() != DLL_SIZE || sha256(&dll) != DLL_SHA256 {
        return Err("Original OpenAL DLL entry hash mismatch".into());
    }
    Ok(dll)
}

/// Own and clean only this newly created directory and DLL; no recursive
/// cleanup. The read handle holds a deny-write/deny-delete share until unload.
struct ExtractedDll {
    directory: PathBuf,
    path: PathBuf,
    guard: Option<File>,
}
impl ExtractedDll {
    fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() != DLL_SIZE || sha256(bytes) != DLL_SHA256 {
            return Err("Refusing unsealed OpenAL DLL bytes".into());
        }
        let parent = checked_absolute(&std::env::temp_dir())?;
        let serial = TEMP_SERIAL.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos();
        let directory = parent.join(format!("xyocraft2641-water-audio-{}-{nanos}-{serial}", std::process::id()));
        fs::create_dir(&directory).map_err(|e| format!("Cannot create private OpenAL temp directory: {e}"))?;
        let path = directory.join("OpenAL.dll");
        let mut extracted = Self { directory, path, guard: None };
        let mut output = OpenOptions::new().write(true).create_new(true).share_mode(0)
            .open(&extracted.path).map_err(|e| e.to_string())?;
        output.write_all(bytes).and_then(|_| output.sync_all()).map_err(|e| e.to_string())?;
        drop(output);
        extracted.path = checked_absolute(&extracted.path)?;
        let mut file = OpenOptions::new().read(true).share_mode(SHARE_READ)
            .open(&extracted.path).map_err(|e| e.to_string())?;
        let mut actual = Vec::with_capacity(DLL_SIZE);
        (&mut file).take(DLL_SIZE as u64 + 1).read_to_end(&mut actual).map_err(|e| e.to_string())?;
        if actual.len() != DLL_SIZE || sha256(&actual) != DLL_SHA256 {
            return Err("Extracted OpenAL DLL hash mismatch".into());
        }
        extracted.guard = Some(file);
        Ok(extracted)
    }
}
impl Drop for ExtractedDll {
    fn drop(&mut self) {
        self.guard.take();
        let _ = fs::remove_file(&self.path);
        let _ = fs::remove_dir(&self.directory);
    }
}

// OpenAL/ALC APIs are ordinary C calling convention, not Win32 stdcall.
type AlcDevice = *mut c_void;
type AlcContext = *mut c_void;
type AlcOpenDevice = unsafe extern "C" fn(*const c_char) -> AlcDevice;
type AlcCloseDevice = unsafe extern "C" fn(AlcDevice) -> c_char;
type AlcCreateContext = unsafe extern "C" fn(AlcDevice, *const i32) -> AlcContext;
type AlcMakeContextCurrent = unsafe extern "C" fn(AlcContext) -> c_char;
type AlcGetCurrentContext = unsafe extern "C" fn() -> AlcContext;
type AlcDestroyContext = unsafe extern "C" fn(AlcContext);
type AlGetError = unsafe extern "C" fn() -> i32;
type AlGen = unsafe extern "C" fn(i32, *mut u32);
type AlDelete = unsafe extern "C" fn(i32, *const u32);
type AlBufferData = unsafe extern "C" fn(u32, i32, *const c_void, i32, i32);
type AlSourceI = unsafe extern "C" fn(u32, i32, i32);
type AlSourceF = unsafe extern "C" fn(u32, i32, f32);
type AlSource3F = unsafe extern "C" fn(u32, i32, f32, f32, f32);
type AlSourceAction = unsafe extern "C" fn(u32);
type AlGetSourceI = unsafe extern "C" fn(u32, i32, *mut i32);
type AlListenerF = unsafe extern "C" fn(i32, f32);
type AlListener3F = unsafe extern "C" fn(i32, f32, f32, f32);
type AlListenerFV = unsafe extern "C" fn(i32, *const f32);
type AlEnable = unsafe extern "C" fn(i32);
type AlIsExtensionPresent = unsafe extern "C" fn(*const c_char) -> c_char;

struct Api {
    open_device: AlcOpenDevice, close_device: AlcCloseDevice,
    create_context: AlcCreateContext, make_current: AlcMakeContextCurrent,
    current_context: AlcGetCurrentContext, destroy_context: AlcDestroyContext,
    get_error: AlGetError,
    gen_buffers: AlGen, delete_buffers: AlDelete, buffer_data: AlBufferData,
    gen_sources: AlGen, delete_sources: AlDelete, source_i: AlSourceI,
    source_f: AlSourceF, source_3f: AlSource3F, source_play: AlSourceAction,
    source_stop: AlSourceAction, get_source_i: AlGetSourceI,
    listener_f: AlListenerF, listener_3f: AlListener3F, listener_fv: AlListenerFV,
    enable: AlEnable, is_extension_present: AlIsExtensionPresent,
}

impl Api {
    unsafe fn load(module: HMODULE) -> Result<Self, String> {
        macro_rules! symbol {
            ($name:literal, $ty:ty) => {{
                let p = unsafe { GetProcAddress(module, concat!($name, "\0").as_ptr()) }
                    .ok_or_else(|| format!("Original OpenAL missing {}", $name))?;
                // Each named exported C API is converted to its exact signature.
                unsafe { std::mem::transmute::<unsafe extern "system" fn() -> isize, $ty>(p) }
            }};
        }
        Ok(Self {
            open_device: symbol!("alcOpenDevice", AlcOpenDevice),
            close_device: symbol!("alcCloseDevice", AlcCloseDevice),
            create_context: symbol!("alcCreateContext", AlcCreateContext),
            make_current: symbol!("alcMakeContextCurrent", AlcMakeContextCurrent),
            current_context: symbol!("alcGetCurrentContext", AlcGetCurrentContext),
            destroy_context: symbol!("alcDestroyContext", AlcDestroyContext),
            get_error: symbol!("alGetError", AlGetError),
            gen_buffers: symbol!("alGenBuffers", AlGen),
            delete_buffers: symbol!("alDeleteBuffers", AlDelete),
            buffer_data: symbol!("alBufferData", AlBufferData),
            gen_sources: symbol!("alGenSources", AlGen),
            delete_sources: symbol!("alDeleteSources", AlDelete),
            source_i: symbol!("alSourcei", AlSourceI),
            source_f: symbol!("alSourcef", AlSourceF),
            source_3f: symbol!("alSource3f", AlSource3F),
            source_play: symbol!("alSourcePlay", AlSourceAction),
            source_stop: symbol!("alSourceStop", AlSourceAction),
            get_source_i: symbol!("alGetSourcei", AlGetSourceI),
            listener_f: symbol!("alListenerf", AlListenerF),
            listener_3f: symbol!("alListener3f", AlListener3F),
            listener_fv: symbol!("alListenerfv", AlListenerFV),
            enable: symbol!("alEnable", AlEnable),
            is_extension_present: symbol!("alIsExtensionPresent", AlIsExtensionPresent),
        })
    }
    fn check(&self, operation: &str) -> Result<(), String> {
        let e = unsafe { (self.get_error)() };
        if e != 0 { Err(format!("Original OpenAL {operation} error 0x{e:X}")) } else { Ok(()) }
    }
}

struct Library { module: HMODULE, api: Api, _extracted: ExtractedDll }
impl Library {
    fn load(shared: &Path) -> Result<Self, String> {
        let extracted = ExtractedDll::from_bytes(&original_dll(shared)?)?;
        let wide: Vec<u16> = extracted.path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let module = unsafe { LoadLibraryExW(wide.as_ptr(), null_mut(),
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32) };
        if module.is_null() {
            return Err(format!("Exact original OpenAL load failed: {}", std::io::Error::last_os_error()));
        }
        let loaded = (|| {
            let mut name = vec![0u16; 32_768];
            let n = unsafe { GetModuleFileNameW(module, name.as_mut_ptr(), name.len() as u32) } as usize;
            if n == 0 || n >= name.len() { return Err("Cannot identify loaded OpenAL module".into()); }
            use std::os::windows::ffi::OsStringExt;
            let actual = PathBuf::from(std::ffi::OsString::from_wide(&name[..n]));
            if checked_absolute(&actual)? != extracted.path {
                return Err("Loaded OpenAL module path differs from sealed absolute DLL".into());
            }
            unsafe { Api::load(module) }
        })();
        match loaded {
            Ok(api) => Ok(Self { module, api, _extracted: extracted }),
            Err(e) => { unsafe { FreeLibrary(module); } Err(e) }
        }
    }
}
impl Drop for Library {
    fn drop(&mut self) { unsafe { FreeLibrary(self.module); } }
}

const AL_POSITION: i32 = 0x1004;
const AL_ORIENTATION: i32 = 0x100F;
const AL_VELOCITY: i32 = 0x1006;
const AL_GAIN: i32 = 0x100A;
const AL_PITCH: i32 = 0x1003;
const AL_SOURCE_RELATIVE: i32 = 0x202;
const AL_LOOPING: i32 = 0x1007;
const AL_BUFFER: i32 = 0x1009;
const AL_REFERENCE_DISTANCE: i32 = 0x1020;
const AL_ROLLOFF_FACTOR: i32 = 0x1021;
const AL_MAX_DISTANCE: i32 = 0x1023;
const AL_FORMAT_MONO16: i32 = 0x1101;
const AL_FORMAT_STEREO16: i32 = 0x1103;
const AL_SOURCE_STATE: i32 = 0x1010;
const AL_PLAYING: i32 = 0x1012;
const AL_PAUSED: i32 = 0x1013;
const AL_SOURCE_DISTANCE_MODEL: i32 = 0x200;
const AL_DISTANCE_MODEL: i32 = 0xD000;
const AL_LINEAR_DISTANCE: i32 = 0xD003;

#[derive(Clone, Copy)]
struct Active { source: u32, buffer: u32 }
fn finite3(v: [f32; 3]) -> bool { v.into_iter().all(f32::is_finite) }

/// Thread-local audio owner. Not Send/Sync; creation, calls and drop belong
/// to the same game thread. A failed local audio init must be reported, not
/// silently replaced by another DLL or fabricated successful playback.
pub struct WaterAudioBackend {
    library: Library,
    device: AlcDevice,
    context: AlcContext,
    active: Vec<Active>,
    _same_thread: PhantomData<Rc<()>>,
}
impl WaterAudioBackend {
    /// Uses only the installed local XyoLauncher shared 26.4.1 resources.
    pub fn open_default() -> Result<Self, String> {
        let local = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA missing")?;
        Self::open_shared(&PathBuf::from(local).join("XyoLauncher").join("shared"))
    }

    /// Explicit local root, still exact-pinned to the original 26.4.1 files.
    pub fn open_shared(shared: &Path) -> Result<Self, String> {
        let library = Library::load(shared)?;
        let a = &library.api;
        if !unsafe { (a.current_context)() }.is_null() {
            return Err("Existing OpenAL current context; refusing to replace it".into());
        }
        let device = unsafe { (a.open_device)(null()) };
        if device.is_null() { return Err("Original OpenAL default audio device unavailable".into()); }
        let context = unsafe { (a.create_context)(device, null()) };
        if context.is_null() {
            unsafe { (a.close_device)(device); }
            return Err("Original OpenAL context creation failed".into());
        }
        if unsafe { (a.make_current)(context) } == 0 {
            unsafe { (a.destroy_context)(context); (a.close_device)(device); }
            return Err("Original OpenAL context activation failed".into());
        }
        let backend = Self { library, device, context, active: Vec::new(), _same_thread: PhantomData };
        let a = &backend.library.api;
        if unsafe { (a.is_extension_present)(b"AL_EXT_source_distance_model\0".as_ptr().cast()) } == 0 {
            return Err("Original OpenAL source distance-model extension unavailable".into());
        }
        unsafe { (a.enable)(AL_SOURCE_DISTANCE_MODEL); }
        a.check("per-source distance model extension")?;
        Ok(backend)
    }

    fn current(&self) -> Result<(), String> {
        if unsafe { (self.library.api.current_context)() } != self.context {
            return Err("Original OpenAL context is no longer current on its owner thread".into());
        }
        Ok(())
    }

    /// Original camera coordinates directly (no axis inversion). Forward and
    /// up should already be the camera's unit vectors. No system gain change.
    pub fn set_listener(&self, position: [f32; 3], forward: [f32; 3], up: [f32; 3]) -> Result<(), String> {
        self.current()?;
        if !finite3(position) || !finite3(forward) || !finite3(up)
            || forward.iter().all(|&v| v == 0.) || up.iter().all(|&v| v == 0.)
        { return Err("Invalid original listener coordinates".into()); }
        let orientation = [forward[0], forward[1], forward[2], up[0], up[1], up[2]];
        let a = &self.library.api;
        unsafe {
            (a.listener_3f)(AL_POSITION, position[0], position[1], position[2]);
            (a.listener_fv)(AL_ORIENTATION, orientation.as_ptr());
            (a.listener_3f)(AL_VELOCITY, 0., 0., 0.);
        }
        a.check("listener")
    }

    /// Game master-volume option only: OpenAL context listener gain, not
    /// Windows audio volume/mute. Do not call with synthetic QA overrides in
    /// release gameplay.
    pub fn set_master_gain(&self, gain: f32) -> Result<(), String> {
        self.current()?;
        if !gain.is_finite() { return Err("Nonfinite game master gain".into()); }
        unsafe { (self.library.api.listener_f)(AL_GAIN, gain.clamp(0., 1.)); }
        self.library.api.check("master gain")
    }

    /// Position is the actual player/entity source location, including HUD
    /// bubble pops (original LocalPlayer plays these through world sound).
    /// base_distance is the original sound entry attenuation distance (16
    /// for the default fixtures), multiplied by max(raw volume, 1).
    /// category_gain and gain_by_source are the original game's option and
    /// source gain, not OS controls.
    pub fn play_world(
        &mut self, pcm: &PcmSound, position: [f32; 3],
        event_volume: f32, event_pitch: f32, category_gain: f32,
        gain_by_source: f32, base_distance: f32,
    ) -> Result<(), String> {
        self.current()?;
        if !finite3(position)
            || [event_volume, event_pitch, category_gain, gain_by_source, base_distance, pcm.volume, pcm.pitch]
                .into_iter().any(|v| !v.is_finite())
            || gain_by_source < 0. || base_distance <= 0.
        { return Err("Invalid source water sound parameters".into()); }
        let raw_volume = event_volume * pcm.volume;
        let gain = raw_volume.clamp(0., 1.) * category_gain.clamp(0., 1.) * gain_by_source;
        let pitch = (event_pitch * pcm.pitch).clamp(0.5, 2.);
        let distance = raw_volume.max(1.) * base_distance;
        if !raw_volume.is_finite() || !gain.is_finite() || !distance.is_finite() {
            return Err("Overflowed source water sound parameters".into());
        }
        if gain == 0. { return Ok(()); }
        let format = match pcm.channels {
            1 => AL_FORMAT_MONO16, 2 => AL_FORMAT_STEREO16,
            _ => return Err("Unsupported water PCM channels".into()),
        };
        if pcm.samples.is_empty() || pcm.samples.len() % pcm.channels as usize != 0
            || pcm.rate == 0 || pcm.rate > 192_000 || pcm.samples.len() > 8_000_000
        { return Err("Invalid bounded water PCM".into()); }
        let bytes = i32::try_from(pcm.samples.len() * std::mem::size_of::<i16>()).map_err(|e| e.to_string())?;
        self.update()?;
        if self.active.len() >= MAX_ACTIVE_SOURCES {
            return Err("Bounded water OpenAL source limit reached".into());
        }
        let a = &self.library.api;
        let mut active = Active { source: 0, buffer: 0 };
        let result = (|| {
            unsafe { (a.gen_buffers)(1, &mut active.buffer); }
            a.check("create PCM buffer")?;
            if active.buffer == 0 { return Err("Original OpenAL produced no buffer".into()); }
            unsafe { (a.buffer_data)(active.buffer, format, pcm.samples.as_ptr().cast(), bytes, pcm.rate as i32); }
            a.check("upload original PCM")?;
            unsafe { (a.gen_sources)(1, &mut active.source); }
            a.check("create water source")?;
            if active.source == 0 { return Err("Original OpenAL produced no source".into()); }
            unsafe {
                (a.source_i)(active.source, AL_BUFFER, active.buffer as i32);
                (a.source_i)(active.source, AL_SOURCE_RELATIVE, 0);
                (a.source_i)(active.source, AL_LOOPING, 0);
                (a.source_f)(active.source, AL_GAIN, gain);
                (a.source_f)(active.source, AL_PITCH, pitch);
                (a.source_i)(active.source, AL_DISTANCE_MODEL, AL_LINEAR_DISTANCE);
                (a.source_f)(active.source, AL_MAX_DISTANCE, distance);
                (a.source_f)(active.source, AL_ROLLOFF_FACTOR, 1.);
                (a.source_f)(active.source, AL_REFERENCE_DISTANCE, 0.);
                (a.source_3f)(active.source, AL_POSITION, position[0], position[1], position[2]);
                (a.source_3f)(active.source, AL_VELOCITY, 0., 0., 0.);
            }
            a.check("position/gain/pitch/attenuation")?;
            unsafe { (a.source_play)(active.source); }
            a.check("play original water SFX")
        })();
        if let Err(e) = result {
            Self::release(a, active);
            return Err(e);
        }
        self.active.push(active);
        Ok(())
    }

    fn release(a: &Api, active: Active) {
        unsafe {
            if active.source != 0 {
                (a.source_stop)(active.source);
                (a.source_i)(active.source, AL_BUFFER, 0);
                (a.delete_sources)(1, &active.source);
            }
            if active.buffer != 0 { (a.delete_buffers)(1, &active.buffer); }
        }
    }

    /// Call every update/frame while audio is active to retire finished
    /// sources. Does not spawn any worker or alter the audio device settings.
    pub fn update(&mut self) -> Result<(), String> {
        self.current()?;
        let a = &self.library.api;
        let mut i = 0;
        while i < self.active.len() {
            let mut state = 0;
            unsafe { (a.get_source_i)(self.active[i].source, AL_SOURCE_STATE, &mut state); }
            a.check("query water source")?;
            if state == AL_PLAYING || state == AL_PAUSED { i += 1; }
            else { Self::release(a, self.active.swap_remove(i)); a.check("retire water source")?; }
        }
        Ok(())
    }
}
impl Drop for WaterAudioBackend {
    fn drop(&mut self) {
        let a = &self.library.api;
        if unsafe { (a.current_context)() } == self.context {
            for active in self.active.drain(..) { Self::release(a, active); }
            unsafe { (a.make_current)(null_mut()); }
        }
        // If the context was replaced, destroying our non-current context
        // frees its own AL objects without disturbing the replacement.
        unsafe { (a.destroy_context)(self.context); (a.close_device)(self.device); }
        // Library drops afterwards, unloads, then removes the verified DLL.
    }
}

