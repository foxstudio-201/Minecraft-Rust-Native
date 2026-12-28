"""QA-only source-bound metadata for actual natural same-camera initial/reopen BMPs.
Never approves an RGB discrepancy, never alters terrain/screenshots or save files.
"""
import argparse, hashlib, json, pathlib, re
from PIL import Image
import numpy as np
p=argparse.ArgumentParser()
p.add_argument('--candidate',required=True);p.add_argument('--expected-sha',required=True)
p.add_argument('--source',required=True);p.add_argument('--function',required=True)
p.add_argument('--fluid-phase-file',required=True);p.add_argument('--focus',required=True);p.add_argument('--pair',action='append',nargs=4,required=True,metavar=('LABEL','SAVE','BEFORE','REOPEN'))
a=p.parse_args(); root=pathlib.Path(a.focus).resolve(); src=pathlib.Path(a.source).resolve()
def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest().upper()
assert sha(pathlib.Path(a.candidate))==a.expected_sha.upper()
main=(src/'main.rs').read_text(encoding='utf8')
assert 'self.refresh_at(renderer, w, p, env, sky, moon, 1.)' in main
assert 'self.refresh_camera_at(renderer, w, p, p, p.death_camera_eye(1.), env, sky, moon, partial, 1.)' in main
start=main.index('unsafe fn '+a.function+'(')
body=main[start:]; next_fn=re.search(r'\n(?:pub )?(?:unsafe )?fn [a-zA-Z_]+\(',body[10:])
if next_fn: body=body[:next_fn.start()+10]
assert 'renderer.sync(w,p);renderer.draw(w,p,1280,720)' in body
assert 'restore_with_source' in body and 'reopened.stream' in body
# Source route is explicit: from actual save via original restore, load/stream,
# then first same-camera shoot; no tick/warm-up called in this interval.
segments=re.findall(r'restore_with_source.*?shoot\(&mut reopened,',body,re.S)
assert segments and all(not re.search(r'\b(?:tick|advance_leaf_tick|tick_client|tick_drops|refresh_at)\s*\(',s) for s in segments)
phase_file=root/a.fluid_phase_file
phases={}
for l in phase_file.read_text(encoding='utf8').splitlines():
    f=l.split('\t');assert len(f)==9 and f[0] not in phases,l
    phase=None if f[1]=='None' else int(re.fullmatch(r'Some\((\d+)\)',f[1]).group(1))
    phases[f[0]]=dict(actualFluidFrame=phase,actualGameTick=int(f[2]),actualDayTick=int(f[3]),actualRain=float(f[4]),actualThunder=float(f[5]),actualEye=f[6],actualYaw=float(f[7]),actualPitch=float(f[8]))
rows=[]
for name,save_name,before_name,reopen_name in a.pair:
    save=root/save_name; before=root/before_name; reopen=root/reopen_name
    with save.open(encoding='utf8') as f:
        lines={}
        for row in f:
            k=row.split(' ',1)[0]
            if k in ('world_clock','world_weather','player','generator'):
                assert k not in lines
                lines[k]=row.strip().split()[1:]
    assert len(lines['world_clock'])==5 and len(lines['world_weather'])==6
    clock=lines['world_clock']; weather=lines['world_weather']
    img=np.array(Image.open(before).convert('RGB')); again=np.array(Image.open(reopen).convert('RGB'))
    assert img.shape==again.shape==(720,1280,3)
    d=np.abs(img.astype(np.int16)-again.astype(np.int16));changed=np.any(d!=0,axis=2)
    ys,xs=np.where(changed)
    rows.append(dict(label=name,saveSha256=sha(save),sourceGenerator=lines['generator'][0],
        cameraPlayerRecord=lines['player'],serializedWorldClock=dict(dayTotalTicks=int(clock[0]),clockPartialBits=int(clock[1]),
        clockRateBits=int(clock[2]),paused=clock[3]=='true',gameTimeTicks=int(clock[4])),
        serializedWeather=dict(clear=int(weather[0]),rainTimer=int(weather[1]),thunderTimer=int(weather[2]),raining=weather[3]=='true',
        thundering=weather[4]=='true',rngSeedRecord=weather[5]),
        sourceRefreshPartial=1.0,sourceRefreshFrameDeltaTicks=1.0,
        firstReopenedRenderGameTick=int(clock[4]),firstReopenedRenderDayTick=int(clock[0]),
        firstReopenedRenderTickBasis='source route verified: restore serialized clock, stream, first shoot; no intervening tick call; not separately instrumented live time',
        beforeBmpSha256=sha(before),reopenBmpSha256=sha(reopen),rgbChangedPixels=int(changed.sum()),
        rgbMaximumChannelDifference=int(d.max()),rgbChangedBounds=[int(xs.min()),int(ys.min()),int(xs.max()),int(ys.max())] if len(xs) else [],
        comparisonDisposition='exact' if not changed.any() else 'requires scoped independent causal investigation; no tolerance'))
assert set(phases)=={l for name,*_ in a.pair for l in (name,name+'-reopened')}
for row in rows:
    name=row['label'];before=phases[name];reopen=phases[name+'-reopened']
    for frame in (before,reopen):
        assert frame['actualGameTick']==row['serializedWorldClock']['gameTimeTicks']
        assert frame['actualDayTick']==row['serializedWorldClock']['dayTotalTicks']
    assert all(before[k]==reopen[k] for k in ('actualEye','actualYaw','actualPitch','actualRain','actualThunder'))
    row['actualInitialFrame']=before;row['actualReopenedFrame']=reopen
    row['actualFluidPhaseSame']=before['actualFluidFrame']==reopen['actualFluidFrame']
report=dict(candidateSha256=a.expected_sha.upper(),sourceMainSha256=sha(src/'main.rs'),sourceWorldSha256=sha(src/'world.rs'),
            sourceRendererSha256=sha(src/'render.rs'),actualFluidTelemetrySha256=sha(phase_file),sourceClockSha256=sha(src/'clock.rs'),sourceWeatherSha256=sha(src/'weather.rs'),function=a.function,pairs=rows)
out=root/'outdoor-reopen-clock-weather-source-metadata.json'; assert not out.exists()
out.write_text(json.dumps(report,indent=2,ensure_ascii=False)+'\n',encoding='utf8')
print('OUTDOOR_REOPEN_METADATA',sha(out),len(rows),'pairs; no RGB gate relaxed')