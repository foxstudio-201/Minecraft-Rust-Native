"""Read-only three-way cold weather source pixel witness; prints JSON only."""
from pathlib import Path
from PIL import Image
from zipfile import ZipFile
from io import BytesIO
from hashlib import sha256
import itertools
import json
import math
import numpy as np

stage = Path(__file__).resolve().parent
root = stage.parent.parent
qa = root / "qa"
full = qa / "milestone-517dev-manual-bucket-extended-moody"
cold517 = stage / "canonical-weather-cold-context-diagnostic"
cold518 = qa / "milestone-518dev-v39-weather-cold-smoke"
historical498 = qa / "milestone-498dev-v39-weather-cold-smoke"
jar = Path(r"C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar")
names = ["dry-badlands", "clear-ocean", "rain", "rain-no-columns", "snow",
         "old-cave-dry", "old-cave-no-columns"]
hud_xy = (633, 676)

def digest(p):
    return sha256(p.read_bytes()).hexdigest().upper()

def pixels(d, name):
    p = d / ("native-weather-" + name + ".bmp")
    return np.asarray(Image.open(p).convert("RGB")), digest(p)

def mask(a, b):
    return np.any(a != b, axis=2)

def mask_hash(m):
    return sha256(np.ascontiguousarray(m.astype(np.uint8)).tobytes()).hexdigest().upper()

def stats(a, b):
    m = mask(a, b)
    y, x = np.where(m)
    d = np.abs(a.astype(np.int16)-b.astype(np.int16))
    return {"changed": int(m.sum()), "maxChannelDelta": int(d.max()),
            "maskSha256RowMajorU8": mask_hash(m),
            "bbox": [int(x.min()), int(y.min()), int(x.max()), int(y.max())] if len(x) else None}

with ZipFile(jar) as z:
    texture_data = {n: z.read("assets/minecraft/textures/block/"+n+".png")
                    for n in ["ice", "oak_leaves"]}
    ice = np.asarray(Image.open(BytesIO(texture_data["ice"])).convert("RGBA")).astype(int)
    leaf = np.asarray(Image.open(BytesIO(texture_data["oak_leaves"])).convert("RGBA")).astype(int)

frames = {}
images = {}
for name in names:
    a, ha = pixels(full, name)
    b, hb = pixels(cold517, name)
    c, hc = pixels(cold518, name)
    d, hd = pixels(historical498, name)
    images[name] = (a, b, c, d)
    frames[name] = {"q517FullSha256": ha, "q517ColdSha256": hb,
                    "q518ColdSha256": hc, "q498ColdHistoricalSha256": hd,
                    "q517FullToCold": stats(a,b), "q517ColdToQ518Cold": stats(b,c),
                    "q498ColdToQ518Cold": stats(d,c)}
    assert a.shape == b.shape == c.shape == d.shape == (720,1280,3)

# Matching context diagnostic isolates cloud phase before the candidate comparison.
for name in names:
    s = frames[name]["q517FullToCold"]
    if name == "dry-badlands":
        a,b,_,_ = images[name]
        m = mask(a,b)
        assert s["changed"] == 1503 and s["maxChannelDelta"] == 24
        assert not m[230:,:].any()
    else:
        assert s["changed"] == 0 and frames[name]["q517FullSha256"] == frames[name]["q517ColdSha256"]

# The original badlands cactus positions and expected screen coverage.
source_cactus = qa / "milestone-247dev-cactus-worldgen-reference" / "source-cactus-positive-89-144-forward.tsv"
source_rows = {tuple(map(int,row.split("\t")[1:4])):row
               for row in source_cactus.read_text(encoding="utf-8").splitlines()
               if row.startswith("B\t") and "\tair\tBlock{minecraft:cactus}[age=0]" in row}
cactus_groups = [[(1433,72,2306)],[(1435,71,2310)],[(1434,71,2315),(1434,72,2315)]]
bad_eye = (1417.5,105.62,2350.5)
focal = 360/math.tan(math.radians(35))
bad_pitch = math.radians(12)
def cactus_projection(pos):
    x,y,z = pos
    points = []
    for dx,dy,dz in itertools.product((1/16,15/16),(0,1),(1/16,15/16)):
        X,Y,Z = x+dx-bad_eye[0],y+dy-bad_eye[1],z+dz-bad_eye[2]
        v = Y*math.cos(bad_pitch)-Z*math.sin(bad_pitch)
        depth = -(Y*math.sin(bad_pitch)+Z*math.cos(bad_pitch))
        points.append((640+focal*X/depth,360-focal*v/depth))
    return [min(p[0] for p in points), min(p[1] for p in points),
            max(p[0] for p in points), max(p[1] for p in points)]
_,b,c,_ = images["dry-badlands"]
bad = mask(b,c)
union = np.zeros(bad.shape,bool)
cactus = []
for group,expected in zip(cactus_groups,[169,213,148]):
    assert all(p in source_rows for p in group)
    bounds = [cactus_projection(p) for p in group]
    x0,y0 = math.floor(min(k[0] for k in bounds)),math.floor(min(k[1] for k in bounds))
    x1,y1 = math.ceil(max(k[2] for k in bounds)),math.ceil(max(k[3] for k in bounds))
    box = np.zeros(bad.shape,bool);box[y0:y1+1,x0:x1+1] = True
    m = bad & box
    y,x = np.where(m)
    assert int(m.sum()) == expected
    union |= box
    cactus.append({"sourceRows":[source_rows[p] for p in group],
                   "projectedBoundsPerCell": bounds,
                   "changed":int(m.sum()),"observedBBox":[int(x.min()),int(y.min()),int(x.max()),int(y.max())],
                   "maskSha256RowMajorU8":mask_hash(m)})
y,x = np.where(bad & ~union)
assert list(zip(x.tolist(),y.tolist())) == [hud_xy]

# Inverse-project exact nominal source camera and clamped atlas UV endpoints.
# This is an analytical source FACE/texel-pair witness, not GPU sampled-address telemetry.
eye = np.array([.5,np.float32(68)+np.float32(1.62),.5],dtype=float)
p = math.radians(-8);w = math.radians(-20)
rx = np.array([[1,0,0],[0,math.cos(p),-math.sin(p)],[0,math.sin(p),math.cos(p)]])
ry = np.array([[math.cos(w),0,math.sin(w)],[0,1,0],[-math.sin(w),0,math.cos(w)]])
def coord(q):
    return (.001+.998*q)*16
def pair(U,V,observed):
    k = round(U);v = int(V)
    if not 1<=k<=15 or not 0<=v<16 or abs(U-k)>.01:
        return None
    left,right = ice[v,k-1],ice[v,k]
    raw = right[:3]-left[:3]
    direction = 1 if np.dot(raw[:2],observed[:2])>=0 else -1
    src = raw*direction
    norm = np.dot(src[:2],src[:2])
    if not norm:
        return None
    scale = float(np.dot(src[:2],observed[:2])/norm)
    err = float(np.max(np.abs(src[:2]*scale-observed[:2])))
    return {"uTexel":float(U),"vTexel":float(V),"boundaryErrorTexel":abs(U-k),
            "textureRow":v,"leftColumn":k-1,"rightColumn":k,
            "leftRGBA":left.tolist(),"rightRGBA":right.tolist(),
            "sourceDeltaOrientation":"left-to-right" if direction==1 else "right-to-left",
            "sourceDeltaRGB":src.tolist(),"observedDeltaRGB":observed.tolist(),
            "rgScalarFit":scale,"maxRGResidual":err}

def ocean(name):
    _,a,b,_ = images[name]
    m = mask(a,b)
    assert m[hud_xy[1],hud_xy[0]]
    m[hud_xy[1],hud_xy[0]] = False
    yy,xx = np.where(m)
    d = np.array([(xx+.5-640)/focal,(360-yy-.5)/focal,np.full(len(xx),-1.)])
    ray = ry@rx@d
    top = eye[:,None]+ray*((63-eye[1])/ray[1])
    rows = []
    for j,(x,y) in enumerate(zip(xx,yy)):
        obs = b[y,x].astype(int)-a[y,x].astype(int)
        q = top[:,j]
        c = pair(coord(q[0]%1),coord(q[2]%1),obs)
        if c is not None:
            c.update({"face":"top","worldPoint":q.tolist()})
        else:
            candidates = []
            for axis in [0,2]:
                at62 = eye[axis]+ray[axis,j]*(62-eye[1])/ray[1,j]
                lo,hi = sorted([q[axis],at62])
                for k in range(math.ceil(lo),math.floor(hi)+1):
                    q1 = eye+ray[:,j]*((k-eye[axis])/ray[axis,j])
                    if not 62<=q1[1]<=63:
                        continue
                    u = q1[2 if axis==0 else 0]%1
                    if (axis==0 and ray[axis,j]<0) or (axis==2 and ray[axis,j]>0):
                        u = 1-u
                    v = 1-q1[1]%1
                    hit = pair(coord(u),coord(v),obs)
                    if hit is not None:
                        face = ("west" if ray[axis,j]>0 else "east") if axis==0 else ("north" if ray[axis,j]>0 else "south")
                        hit.update({"face":face,"worldPoint":q1.tolist()})
                        candidates.append(hit)
            assert candidates, (name,int(x),int(y),"no source ice boundary candidate")
            c = min(candidates,key=lambda a:(a["maxRGResidual"],a["boundaryErrorTexel"]))
            c["sideCandidateCount"] = len(candidates)
        c.update({"pixel":[int(x),int(y)],"q517ColdRGB":a[y,x].tolist(),"q518ColdRGB":b[y,x].tolist()})
        rows.append(c)
    return {"changedWithoutCommonHUD":len(rows),"top":sum(c["face"]=="top" for c in rows),
            "side":sum(c["face"]!="top" for c in rows),
            "maskSha256RowMajorU8":mask_hash(m),
            "maxRGResidual":max(c["maxRGResidual"] for c in rows),"pixels":rows}

oceans = {n:ocean(n) for n in ["clear-ocean","rain","rain-no-columns"]}
assert [(v["top"],v["side"]) for v in oceans.values()] == [(58,6),(58,7),(58,7)]
assert all(v["maxRGResidual"]<1.1 for v in oceans.values())
extra = [r for r in oceans["rain"]["pixels"] if r["pixel"]==[1027,441]]
assert len(extra)==1 and extra[0]["rightColumn"]==14 and extra[0]["textureRow"]==14
clear_set = {tuple(r["pixel"]) for r in oceans["clear-ocean"]["pixels"]}
rain_set = {tuple(r["pixel"]) for r in oceans["rain"]["pixels"]}
no_col_set = {tuple(r["pixel"]) for r in oceans["rain-no-columns"]["pixels"]}
assert rain_set == no_col_set and rain_set-clear_set == {(1027,441)} and clear_set<=rain_set

# HUD source address uses actual 427x240 gui dimensions, slot4 LEAVES anchor.
xg = (hud_xy[0]+.5)*427/1280
yg = (hud_xy[1]+.5)*240/720
dx = (xg-213)/7
sm = 1+(yg-229+.5*9.4)/3.3
local_x,local_z = (sm+dx)/2,(sm-dx)/2
U,V = coord(local_x),coord(local_z)
assert int(U)==9 and int(V)==12
tint=[72,181,24]
opaque = [int(math.floor(v*t/255+.5)) for v,t in zip(leaf[12,8,:3],tint)]
assert opaque==[52,133,17] and leaf[12,8,3]==255 and leaf[12,9,3]==0
hud_frames = {}
for name,(a,b,c,d) in images.items():
    x,y = hud_xy
    assert a[y,x].tolist()==b[y,x].tolist()==opaque
    hud_frames[name] = {"q517ColdRGB":b[y,x].tolist(),"q518ColdRGB":c[y,x].tolist(),
                        "q498ColdRGB":d[y,x].tolist()}
for name in ["snow","old-cave-dry","old-cave-no-columns"]:
    _,b,c,_ = images[name]
    y,x = np.where(mask(b,c))
    assert list(zip(x.tolist(),y.tolist())) == [hud_xy]

# Same persisted ocean world content, except intentional generator marker.
s517=(cold517/"native-weather-world.xyo").read_bytes()
s518=(cold518/"native-weather-world.xyo").read_bytes()
assert s517.replace(b"generator overworld_source_sugar_cane_v38",b"generator overworld_source_cactus_v39",1)==s518
old_profile=qa/"milestone-239dev-cactus-reference"/"source-ice-block-profile.tsv"
new_profile=qa/"milestone-499dev-cracking-ice-prestage"/"source-profiles"/"source-ice-block-profile.tsv"
assert sorted(old_profile.read_text().splitlines())==sorted(new_profile.read_text().splitlines())
model=qa/"milestone-499dev-cracking-ice-prestage"/"source-model"/"source-cracking-ice-model.tsv"
new_tiles=sorted({row.split("\t")[6] for row in model.read_text().splitlines() if row.startswith("Q\t")})
assert len(new_tiles)==8
atlas_report=full/"reference-assets.txt"
assert "atlas_tiles=205" in atlas_report.read_text() and "atlas_resolution=3280x16" in atlas_report.read_text()

print(json.dumps({
    "scope":"read-only actual cold/fresh comparison; analytical source texel-pair witness, not GPU address telemetry",
    "paths":{"q517Full":str(full),"q517Cold":str(cold517),"q518Cold":str(cold518),"q498HistoricalCold":str(historical498)},
    "q517ColdDiagnosticReceiptSha256":digest(cold517/"diagnostic-receipt.json"),
    "frames":frames,
    "cloud":{"fullToColdOnlyChanged":1503,"maxChannelDelta":24,"yExclusiveMax":230,
             "sourceCause":"full QA ticks world clock 10 times from23995 to24005; cold sets total24005 directly. Clock.tick increments game_time; cloud x(camera+((game_time%period)+partial)*0.030000001), so full has +0.3 world X phase"},
    "cactus":{"source":str(source_cactus),"sourceSha256":digest(source_cactus),
              "cameraEye":bad_eye,"yaw":0,"pitch":-12,"verticalFov":70,"visibleGroups":cactus,
              "allNonHudChangedCovered":530},
    "atlas":{"q517MeasuredTiles":205,"q517MeasuredResolution":"3280x16","q517ReportSha256":digest(atlas_report),
             "q518SourceDerivedTiles":213,"newUniqueSourceTiles":new_tiles,
             "modelOracleSha256":digest(model),"actualQ518AtlasReportNotPersistedInColdProof":True,
             "sourceChange":"8 unique single-texture cracking-ice models inserted after ordinary ice; normalized strip UV denominator grows; ordinary ice pixel texture data unchanged",
             "oldProfileSha256":digest(old_profile),"newProfileSha256":digest(new_profile),"profileRowsEqualAsMultiset":True},
    "iceTexture":{"localJar":str(jar),"pngSha256":sha256(texture_data["ice"]).hexdigest().upper(),
                  "dimensions":[16,16],"alpha":[int(ice[:,:,3].min()),int(ice[:,:,3].max())],
                  "channelRanges":[[int(ice[:,:,i].min()),int(ice[:,:,i].max())] for i in range(3)],
                  "cameraEye":eye.tolist(),"yaw":20,"pitch":-8,"verticalFov":70,
                  "formula":"R_y(-20) @ R_x(-8) @ [(x+.5-640)/f,(360-y-.5)/f,-1], f=360/tan35; plane top y63 or visible vertical cell face y62..63; source face_xy; uv texels=(.001+.998*fraction)*16"},
    "oceanSourceTexelPairs":oceans,
    "rainExtraPixel":extra[0],
    "hud":{"pixel":list(hud_xy),"sourcePngSha256":sha256(texture_data["oak_leaves"]).hexdigest().upper(),
           "guiDimensions":[427,240],"slotAnchor":[213,229],"localTopXZ":[local_x,local_z],"texelUV":[U,V],
           "correctNearestRGBA":leaf[12,9].tolist(),"adjacentOpaqueRGBA":leaf[12,8].tolist(),
           "sourceTint":tint,"adjacentTintedRGB":opaque,"frames":hud_frames},
    "oceanSave":{"q517Sha256":digest(cold517/"native-weather-world.xyo"),"q518Sha256":digest(cold518/"native-weather-world.xyo"),
                 "byteEqualAfterOnlyGeneratorMarkerReplacement":True}
},indent=2))
