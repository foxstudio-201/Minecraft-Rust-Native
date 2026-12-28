// Bounded process-tree-only PCM capture for Minecraft Rust Native QA.
// Source only; compile and run only when coordinated. No default endpoint,
// microphone, system-wide loopback, mixer, or volume APIs are used.
// Installed Win SDK 10.0.26100.0, Windows build 26300, MSVC x64 14.52.
// CLI: QAAudioProcessLoopback.exe PID CREATION_FILETIME EXPECTED_EXE
//      EXE_SHA256 DURATION_MS UNIQUE_EXISTING_QA_DIR
// Capture begins before stdout READY / durable capture-active.txt, for coordinated
// fixture playback. No PASS of sound content is claimed by this helper.
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#ifndef _WIN32_WINNT
#define _WIN32_WINNT 0x0A00
#endif
#ifndef NTDDI_VERSION
#define NTDDI_VERSION 0x0A000010
#endif
#include <windows.h>
#include <mmreg.h>
#include <audioclient.h>
#include <audioclientactivationparams.h>
#include <mmdeviceapi.h>
#include <propidl.h>
#include <bcrypt.h>
#include <wrl.h>
#include <algorithm>
#include <array>
#include <cstdint>
#include <cstdio>
#include <cwchar>
#include <filesystem>
#include <limits>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>
#include <utility>
#pragma comment(lib, "Mmdevapi.lib")
#pragma comment(lib, "Ole32.lib")
#pragma comment(lib, "Bcrypt.lib")

using Microsoft::WRL::ClassicCom;
using Microsoft::WRL::ComPtr;
using Microsoft::WRL::FtmBase;
using Microsoft::WRL::Make;
using Microsoft::WRL::RuntimeClass;
using Microsoft::WRL::RuntimeClassFlags;
namespace fs = std::filesystem;
constexpr DWORD kRate = 44100;
constexpr WORD kChannels = 2;
constexpr WORD kBits = 16;
constexpr WORD kFrameBytes = kChannels * (kBits / 8);
constexpr wchar_t kProject[] = L"D:\\dev\\26.4.1 Rust\\";
constexpr wchar_t kQa[] = L"D:\\dev\\26.4.1 Rust\\qa\\";
constexpr wchar_t kPcmName[] = L"QAAudioProcessLoopback.pcm";
constexpr wchar_t kReadyName[] = L"capture-active.txt";
constexpr wchar_t kReceiptName[] = L"QAAudioProcessLoopback.receipt.json";

struct Handle {
    HANDLE h = INVALID_HANDLE_VALUE;
    Handle() = default;
    explicit Handle(HANDLE value) : h(value) {}
    Handle(const Handle&) = delete;
    Handle& operator=(const Handle&) = delete;
    ~Handle() { if (valid()) CloseHandle(h); }
    bool valid() const { return h != nullptr && h != INVALID_HANDLE_VALUE; }
    HANDLE get() const { return h; }
};
std::string hex32(unsigned long v) {
    char str[16]{};
    std::snprintf(str, sizeof(str), "0x%08lX", v);
    return str;
}
[[noreturn]] void win_fail(const char* operation) {
    const DWORD error = GetLastError();
    throw std::runtime_error(std::string(operation) + ": Win32 " + std::to_string(error));
}
void check(HRESULT result, const char* operation) {
    if (FAILED(result)) throw std::runtime_error(std::string(operation) + ": HRESULT " +
        hex32(static_cast<unsigned long>(result)));
}
void check_nt(NTSTATUS result, const char* operation) {
    if (result < 0) throw std::runtime_error(std::string(operation) + ": NTSTATUS " +
        hex32(static_cast<unsigned long>(result)));
}
std::string utf8(const std::wstring& str) {
    if (str.empty()) return {};
    int size = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, str.data(),
        static_cast<int>(str.size()), nullptr, 0, nullptr, nullptr);
    if (!size) win_fail("WideCharToMultiByte size");
    std::string out(size, '\0');
    if (WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, str.data(),
        static_cast<int>(str.size()), out.data(), size, nullptr, nullptr) != size)
        win_fail("WideCharToMultiByte");
    return out;
}
std::string json(const std::string& str) {
    std::string out = "\"";
    static constexpr char digits[] = "0123456789ABCDEF";
    for (unsigned char c : str) {
        if (c == '"' || c == '\\') { out += '\\'; out += static_cast<char>(c); }
        else if (c < 32) { out += "\\u00"; out += digits[c >> 4]; out += digits[c & 15]; }
        else out += static_cast<char>(c);
    }
    return out + "\"";
}
bool under(const std::wstring& p, const wchar_t* prefix) {
    const size_t n = std::wcslen(prefix);
    return p.size() > n && _wcsnicmp(p.c_str(), prefix, n) == 0;
}
fs::path checked_path(const fs::path& raw, const wchar_t* scope, bool directory) {
    if (!raw.is_absolute() || raw.root_name().native().size() != 2 ||
        raw.root_name().native()[1] != L':')
        throw std::runtime_error("Only absolute drive paths accepted");
    for (const auto& part : raw)
        if (part == L"." || part == L"..") throw std::runtime_error("Unsafe path component");
    fs::path p = raw.lexically_normal();
    if (!under(p.native(), scope)) throw std::runtime_error("Path outside exact project QA scope");
    for (fs::path a = p; !a.empty(); ) {
        DWORD attr = GetFileAttributesW(a.c_str());
        if (attr == INVALID_FILE_ATTRIBUTES) win_fail("GetFileAttributesW");
        if (attr & FILE_ATTRIBUTE_REPARSE_POINT) throw std::runtime_error("Reparse point refused");
        fs::path next = a.parent_path();
        if (next == a) break;
        a = std::move(next);
    }
    DWORD attr = GetFileAttributesW(p.c_str());
    if (((attr & FILE_ATTRIBUTE_DIRECTORY) != 0) != directory)
        throw std::runtime_error("Unexpected file/directory type");
    return p;
}
void require_absent(const fs::path& file) {
    if (GetFileAttributesW(file.c_str()) != INVALID_FILE_ATTRIBUTES)
        throw std::runtime_error("Output already exists: refusing overwrite");
    DWORD e = GetLastError();
    if (e != ERROR_FILE_NOT_FOUND) throw std::runtime_error("Cannot establish absent output");
}
uint64_t decimal(const wchar_t* text, uint64_t limit) {
    if (!text || !*text) throw std::runtime_error("Missing numeric argument");
    uint64_t value = 0;
    for (const wchar_t* it = text; *it; ++it) {
        if (*it < L'0' || *it > L'9') throw std::runtime_error("Nondecimal numeric argument");
        const uint64_t digit = *it - L'0';
        if (digit > limit || value > (limit - digit) / 10) throw std::runtime_error("Numeric overflow");
        value = value * 10 + digit;
    }
    return value;
}
std::string expected_hash(const wchar_t* raw) {
    std::string out;
    for (const wchar_t* p = raw; *p; ++p) {
        wchar_t c = *p;
        if (c >= L'a' && c <= L'f') c -= L'a' - L'A';
        if (!((c >= L'0' && c <= L'9') || (c >= L'A' && c <= L'F')))
            throw std::runtime_error("Expected SHA256 must be hex");
        out += static_cast<char>(c);
    }
    if (out.size() != 64) throw std::runtime_error("Expected SHA256 must have 64 digits");
    return out;
}
uint64_t process_created(HANDLE p) {
    FILETIME created{}, exited{}, kernel{}, user{};
    if (!GetProcessTimes(p, &created, &exited, &kernel, &user)) win_fail("GetProcessTimes");
    return (uint64_t(created.dwHighDateTime) << 32) | created.dwLowDateTime;
}
void require_live(HANDLE process, uint64_t expected) {
    if (WaitForSingleObject(process, 0) != WAIT_TIMEOUT || process_created(process) != expected)
        throw std::runtime_error("Target PID/creation identity no longer live");
}
fs::path image_path(HANDLE process) {
    std::wstring path(32768, L'\0');
    DWORD length = static_cast<DWORD>(path.size());
    if (!QueryFullProcessImageNameW(process, 0, path.data(), &length))
        win_fail("QueryFullProcessImageNameW");
    path.resize(length);
    return checked_path(fs::path(path), kProject, false);
}

class Sha256 {
    BCRYPT_ALG_HANDLE alg_ = nullptr;
    BCRYPT_HASH_HANDLE hash_ = nullptr;
    std::vector<UCHAR> object_;
public:
    Sha256() {
        check_nt(BCryptOpenAlgorithmProvider(&alg_, BCRYPT_SHA256_ALGORITHM, nullptr, 0),
            "BCryptOpenAlgorithmProvider");
        try {
            DWORD size = 0, cb = 0, digest = 0;
            check_nt(BCryptGetProperty(alg_, BCRYPT_OBJECT_LENGTH,
                reinterpret_cast<PUCHAR>(&size), sizeof(size), &cb, 0), "SHA256 object length");
            check_nt(BCryptGetProperty(alg_, BCRYPT_HASH_LENGTH,
                reinterpret_cast<PUCHAR>(&digest), sizeof(digest), &cb, 0), "SHA256 digest length");
            if (!size || size > 1u << 20 || digest != 32) throw std::runtime_error("Invalid SHA256 provider");
            object_.resize(size);
            check_nt(BCryptCreateHash(alg_, &hash_, object_.data(),
                static_cast<ULONG>(object_.size()), nullptr, 0, 0), "BCryptCreateHash");
        } catch (...) { if (alg_) BCryptCloseAlgorithmProvider(alg_, 0); throw; }
    }
    Sha256(const Sha256&) = delete;
    ~Sha256() {
        if (hash_) BCryptDestroyHash(hash_);
        if (alg_) BCryptCloseAlgorithmProvider(alg_, 0);
    }
    void add(const uint8_t* p, size_t n) {
        if (n > std::numeric_limits<ULONG>::max()) throw std::runtime_error("Hash input too large");
        if (n) check_nt(BCryptHashData(hash_, const_cast<PUCHAR>(p), static_cast<ULONG>(n), 0), "BCryptHashData");
    }
    std::string finish() {
        std::array<UCHAR, 32> digest{};
        check_nt(BCryptFinishHash(hash_, digest.data(), static_cast<ULONG>(digest.size()), 0), "BCryptFinishHash");
        std::string result; result.reserve(64);
        static constexpr char hex[] = "0123456789ABCDEF";
        for (auto b : digest) { result += hex[b >> 4]; result += hex[b & 15]; }
        return result;
    }
};
std::string hash_handle(HANDLE file) {
    LARGE_INTEGER zero{};
    if (!SetFilePointerEx(file, zero, nullptr, FILE_BEGIN)) win_fail("Seek image for SHA256");
    Sha256 sha;
    std::vector<uint8_t> buf(65536);
    for (;;) {
        DWORD count = 0;
        if (!ReadFile(file, buf.data(), static_cast<DWORD>(buf.size()), &count, nullptr))
            win_fail("Read candidate image for SHA256");
        if (!count) break;
        sha.add(buf.data(), count);
    }
    return sha.finish();
}
void write_all(HANDLE file, const void* ptr, size_t bytes) {
    const auto* data = static_cast<const uint8_t*>(ptr);
    while (bytes) {
        const DWORD requested = static_cast<DWORD>(std::min<size_t>(bytes, 65536));
        DWORD written = 0;
        if (!WriteFile(file, data, requested, &written, nullptr) || written != requested)
            win_fail("WriteFile capture output");
        data += written; bytes -= written;
    }
    if (!FlushFileBuffers(file)) win_fail("FlushFileBuffers capture output");
}
void write_new(const fs::path& path, const void* data, size_t bytes) {
    Handle out(CreateFileW(path.c_str(), GENERIC_WRITE, FILE_SHARE_READ,
        nullptr, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, nullptr));
    if (!out.valid()) win_fail("Create new capture output");
    write_all(out.get(), data, bytes);
}

class Completion final : public RuntimeClass<RuntimeClassFlags<ClassicCom>,
                                             IActivateAudioInterfaceCompletionHandler, FtmBase> {
public:
    Handle done{CreateEventW(nullptr, TRUE, FALSE, nullptr)};
    HRESULT status = E_PENDING;
    ComPtr<IAudioClient> client;
    STDMETHOD(ActivateCompleted)(IActivateAudioInterfaceAsyncOperation* operation) override {
        ComPtr<IUnknown> result;
        HRESULT activation = E_FAIL;
        HRESULT hr = operation->GetActivateResult(&activation, result.GetAddressOf());
        if (SUCCEEDED(hr)) hr = activation;
        if (SUCCEEDED(hr)) hr = result ? result.As(&client) : E_POINTER;
        status = hr;
        if (done.valid()) SetEvent(done.get());
        return S_OK;
    }
};
struct ComInit {
    ComInit() { check(CoInitializeEx(nullptr, COINIT_MULTITHREADED), "CoInitializeEx"); }
    ~ComInit() { CoUninitialize(); }
};
struct StopClient {
    IAudioClient* client = nullptr;
    ~StopClient() { if (client) client->Stop(); }
};
struct Stats {
    uint64_t frames = 0, packets = 0, silentFrames = 0, nonzeroSamples = 0;
    uint64_t discontinuities = 0, lateDiscontinuities = 0, timestampErrors = 0, sumSquares = 0;
    uint64_t elapsedMs = 0, captureStartTickMs = 0, firstPacketDevicePos = 0, lastPacketDevicePos = 0;
    uint64_t firstPacketQpc100ns = 0, lastPacketQpc100ns = 0;
    unsigned peak = 0;
};

void append_packet(std::vector<uint8_t>& pcm, const BYTE* data, UINT32 frames,
                   DWORD flags, uint64_t devicePosition, uint64_t qpcPosition, uint64_t maxFrames, Stats& stats) {
    if (!frames || stats.frames + frames > maxFrames)
        throw std::runtime_error("Capture packet frame bounds exceeded");
    if (!stats.packets) { stats.firstPacketDevicePos = devicePosition; stats.firstPacketQpc100ns = qpcPosition; }
    stats.lastPacketDevicePos = devicePosition; stats.lastPacketQpc100ns = qpcPosition;
    if (flags & AUDCLNT_BUFFERFLAGS_DATA_DISCONTINUITY) {
        ++stats.discontinuities;
        if (stats.packets) ++stats.lateDiscontinuities;
    }
    if (flags & AUDCLNT_BUFFERFLAGS_TIMESTAMP_ERROR) ++stats.timestampErrors;
    size_t bytes = static_cast<size_t>(frames) * kFrameBytes;
    if (flags & AUDCLNT_BUFFERFLAGS_SILENT) {
        pcm.insert(pcm.end(), bytes, uint8_t{0});
        stats.silentFrames += frames;
    } else {
        if (!data) throw std::runtime_error("Null non-silent capture packet");
        pcm.insert(pcm.end(), data, data + bytes);
        for (size_t i = 0; i < bytes; i += 2) {
            const uint16_t u = static_cast<uint16_t>(data[i]) |
                static_cast<uint16_t>(data[i + 1] << 8);
            const int v = u < 32768 ? int(u) : int(u) - 65536;
            if (v) ++stats.nonzeroSamples;
            const unsigned a = static_cast<unsigned>(v < 0 ? -v : v);
            stats.peak = std::max(stats.peak, a);
            stats.sumSquares += uint64_t(a) * a;
        }
    }
    stats.frames += frames;
    ++stats.packets;
}

void capture_process(DWORD pid, HANDLE process, uint64_t creation, DWORD durationMs,
                     const fs::path& readyPath, std::vector<uint8_t>& pcm, Stats& stats) {
    require_live(process, creation);
    ComInit com;
    auto callback = Make<Completion>();
    if (!callback || !callback->done.valid()) throw std::runtime_error("Cannot create activation callback/event");
    AUDIOCLIENT_ACTIVATION_PARAMS activation{};
    activation.ActivationType = AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK;
    activation.ProcessLoopbackParams.TargetProcessId = pid;
    activation.ProcessLoopbackParams.ProcessLoopbackMode = PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE;
    PROPVARIANT variant{};
    variant.vt = VT_BLOB;
    variant.blob.cbSize = sizeof(activation);
    variant.blob.pBlobData = reinterpret_cast<BYTE*>(&activation);
    // This PROPVARIANT references stack storage, so do not PropVariantClear.
    ComPtr<IActivateAudioInterfaceAsyncOperation> operation;
    check(ActivateAudioInterfaceAsync(VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
        __uuidof(IAudioClient), &variant, callback.Get(), operation.GetAddressOf()),
        "ActivateAudioInterfaceAsync(process tree only)");
    HANDLE activateWait[] = { process, callback->done.get() };
    DWORD waited = WaitForMultipleObjects(2, activateWait, FALSE, 20000);
    if (waited != WAIT_OBJECT_0 + 1)
        throw std::runtime_error("Target exited, activation timed out or activation wait failed");
    check(callback->status, "Process loopback activation");
    ComPtr<IAudioClient> audio = callback->client;
    if (!audio) throw std::runtime_error("Process loopback did not return IAudioClient");
    require_live(process, creation);

    // The virtual process-loopback device does not expose a physical endpoint
    // mix format. Request the standard Microsoft process-loopback PCM format.
    WAVEFORMATEX format{};
    format.wFormatTag = WAVE_FORMAT_PCM;
    format.nChannels = kChannels;
    format.nSamplesPerSec = kRate;
    format.wBitsPerSample = kBits;
    format.nBlockAlign = kFrameBytes;
    format.nAvgBytesPerSec = kRate * kFrameBytes;
    constexpr DWORD flags = AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK;
    check(audio->Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 0, 0, &format, nullptr),
        "IAudioClient::Initialize(process-loopback PCM)");
    Handle samplesReady(CreateEventW(nullptr, FALSE, FALSE, nullptr));
    if (!samplesReady.valid()) win_fail("CreateEvent capture");
    check(audio->SetEventHandle(samplesReady.get()), "IAudioClient::SetEventHandle");
    ComPtr<IAudioCaptureClient> capture;
    check(audio->GetService(__uuidof(IAudioCaptureClient),
        reinterpret_cast<void**>(capture.GetAddressOf())), "IAudioClient::GetService(capture)");
    const uint64_t maxFrames = (uint64_t(durationMs) + 2000) * kRate / 1000;
    pcm.reserve(static_cast<size_t>(maxFrames) * kFrameBytes);
    require_live(process, creation);
    check(audio->Start(), "IAudioClient::Start");
    StopClient stop{audio.Get()};
    const ULONGLONG begin = GetTickCount64();
    stats.captureStartTickMs = begin;
    const ULONGLONG deadline = begin + durationMs;
    std::ostringstream ready;
    ready << "{\"mode\":\"include_target_process_tree\",\"pid\":" << pid
          << ",\"creationFiletime\":\"" << creation << "\",\"durationMs\":" << durationMs
          << ",\"captureStartTickMs\":" << begin << "}";
    const auto readyText = ready.str();
    write_new(readyPath, readyText.data(), readyText.size());
    std::puts("QAAudioProcessLoopback READY");
    std::fflush(stdout);

    HANDLE captureWait[] = { process, samplesReady.get() };
    while (GetTickCount64() < deadline) {
        const ULONGLONG now = GetTickCount64();
        if (now >= deadline) break;
        const DWORD remaining = static_cast<DWORD>(deadline - now);
        DWORD event = WaitForMultipleObjects(2, captureWait, FALSE, remaining);
        if (event == WAIT_TIMEOUT) break;
        if (event != WAIT_OBJECT_0 + 1) throw std::runtime_error("Target exited/capture wait failed");
        while (GetTickCount64() < deadline) {
            UINT32 packetFrames = 0;
            check(capture->GetNextPacketSize(&packetFrames), "GetNextPacketSize");
            if (!packetFrames) break;
            BYTE* data = nullptr; UINT32 frames = 0; DWORD packetFlags = 0;
            UINT64 position = 0, qpc = 0;
            HRESULT hr = capture->GetBuffer(&data, &frames, &packetFlags, &position, &qpc);
            if (hr == AUDCLNT_S_BUFFER_EMPTY) break;
            check(hr, "IAudioCaptureClient::GetBuffer");
            try {
                append_packet(pcm, data, frames, packetFlags, position, qpc, maxFrames, stats);
            } catch (...) { capture->ReleaseBuffer(frames); throw; }
            check(capture->ReleaseBuffer(frames), "IAudioCaptureClient::ReleaseBuffer");
        }
    }
    check(audio->Stop(), "IAudioClient::Stop");
    stop.client = nullptr;
    stats.elapsedMs = GetTickCount64() - begin;
    require_live(process, creation);
    if (stats.elapsedMs < durationMs || stats.elapsedMs > uint64_t(durationMs) + 2000)
        throw std::runtime_error("Capture elapsed duration mismatch");
    if (!stats.frames || pcm.size() != stats.frames * kFrameBytes)
        throw std::runtime_error("No complete PCM frames or frame-byte mismatch");
    if (stats.lateDiscontinuities || stats.timestampErrors)
        throw std::runtime_error("Capture continuity/timestamp error");
}

int wmain(int argc, wchar_t** argv) {
    try {
        if (argc != 7) throw std::runtime_error(
            "Usage: QAAudioProcessLoopback PID CREATION_FILETIME EXPECTED_EXE EXE_SHA256 DURATION_MS EXISTING_QA_DIR");
        DWORD pid = static_cast<DWORD>(decimal(argv[1], std::numeric_limits<DWORD>::max()));
        uint64_t creation = decimal(argv[2], std::numeric_limits<uint64_t>::max());
        if (!pid || !creation || pid == GetCurrentProcessId())
            throw std::runtime_error("Invalid target identity");
        auto expectedImage = checked_path(fs::path(argv[3]), kProject, false);
        auto expectedSha = expected_hash(argv[4]);
        DWORD durationMs = static_cast<DWORD>(decimal(argv[5], 30000));
        if (durationMs < 1000) throw std::runtime_error("Duration must be 1000..30000 milliseconds");
        auto outputDir = checked_path(fs::path(argv[6]), kQa, true);
        // Only a coordinated audio-only QA fixture may be captured.
        (void)checked_path(outputDir / L"audio-ready.txt", kQa, false);
        auto pcmPath = outputDir / kPcmName;
        auto readyPath = outputDir / kReadyName;
        auto receiptPath = outputDir / kReceiptName;
        require_absent(pcmPath); require_absent(readyPath); require_absent(receiptPath);

        Handle process(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE, FALSE, pid));
        if (!process.valid()) win_fail("OpenProcess exact target");
        require_live(process.get(), creation);
        auto actualImage = image_path(process.get());
        if (_wcsicmp(expectedImage.c_str(), actualImage.c_str()) != 0)
            throw std::runtime_error("Process image path mismatch");
        // Hold exact image read-only (no write/delete share) throughout the
        // attempt. Restrict capture to the explicitly verified game process.
        Handle image(CreateFileW(actualImage.c_str(), GENERIC_READ, FILE_SHARE_READ,
            nullptr, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, nullptr));
        if (!image.valid()) win_fail("Open exact process image");
        const auto actualSha = hash_handle(image.get());
        if (actualSha != expectedSha) throw std::runtime_error("Process image SHA256 mismatch");
        require_live(process.get(), creation);

        // Reserve fresh receipt before opening audio. A crash/empty receipt
        // cannot be interpreted as completion or permit stale overwrite.
        Handle receipt(CreateFileW(receiptPath.c_str(), GENERIC_WRITE, FILE_SHARE_READ,
            nullptr, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, nullptr));
        if (!receipt.valid()) win_fail("Reserve capture receipt");
        Stats stats;
        std::vector<uint8_t> pcm;
        std::string status = "HOLD", reason = "Capture did not complete", pcmSha;
        try {
            capture_process(pid, process.get(), creation, durationMs, readyPath, pcm, stats);
            require_live(process.get(), creation);
            if (hash_handle(image.get()) != actualSha) throw std::runtime_error("Target image SHA256 changed");
            Sha256 hash; hash.add(pcm.data(), pcm.size()); pcmSha = hash.finish();
            write_new(pcmPath, pcm.data(), pcm.size());
            status = "CAPTURE_COMPLETE";
            reason = "Process-only target-tree PCM captured; independent source/audio review required";
        } catch (const std::exception& e) { reason = e.what(); }

        std::ostringstream report;
        report << "{\n"
          << "  \"schema\":1,\n  \"status\":" << json(status)
          << ",\n  \"reason\":" << json(reason)
          << ",\n  \"mode\":\"PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE\""
          << ",\n  \"device\":\"VAD\\\\Process_Loopback\""
          << ",\n  \"pid\":" << pid
          << ",\n  \"creationFiletime\":" << json(std::to_string(creation))
          << ",\n  \"imagePath\":" << json(utf8(actualImage.native()))
          << ",\n  \"imageSha256\":" << json(actualSha)
          << ",\n  \"durationMs\":" << durationMs
          << ",\n  \"elapsedMs\":" << stats.elapsedMs
          << ",\n  \"captureStartTickMs\":" << stats.captureStartTickMs
          << ",\n  \"firstPacketDevicePosition\":" << stats.firstPacketDevicePos
          << ",\n  \"lastPacketDevicePosition\":" << stats.lastPacketDevicePos
          << ",\n  \"firstPacketQpc100ns\":" << stats.firstPacketQpc100ns
          << ",\n  \"lastPacketQpc100ns\":" << stats.lastPacketQpc100ns
          << ",\n  \"format\":\"s16le\",\n  \"sampleRate\":" << kRate
          << ",\n  \"channels\":" << kChannels
          << ",\n  \"frames\":" << stats.frames
          << ",\n  \"pcmBytes\":" << pcm.size()
          << ",\n  \"packets\":" << stats.packets
          << ",\n  \"silentFrames\":" << stats.silentFrames
          << ",\n  \"nonzeroSamples\":" << stats.nonzeroSamples
          << ",\n  \"peakAbs\":" << stats.peak
          << ",\n  \"sumSquares\":" << stats.sumSquares
          << ",\n  \"discontinuities\":" << stats.discontinuities
          << ",\n  \"lateDiscontinuities\":" << stats.lateDiscontinuities
          << ",\n  \"timestampErrors\":" << stats.timestampErrors
          << ",\n  \"pcmSha256\":" << json(pcmSha)
          << "\n}\n";
        const std::string text = report.str();
        write_all(receipt.get(), text.data(), text.size());
        std::puts(text.c_str());
        return status == "CAPTURE_COMPLETE" ? 0 : 1;
    } catch (const std::exception& e) {
        std::fprintf(stderr, "QAAudioProcessLoopback HOLD: %s\n", e.what());
        return 1;
    }
}


