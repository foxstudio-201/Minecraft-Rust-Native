from pathlib import Path
from PIL import Image
import hashlib,sys,math,json
q=Path(sys.argv[1]).resolve(); root=q.parent
assert root.name=="qa" and q.name=="milestone-499dev-cracking-ice-prestage"
sha=(q/"private-rebase-build-hash.txt").read_text().strip()
h=lambda b:hashlib.sha256(b).hexdigest().upper()
exe=root.parent/"target/cracking-ice-runtime-rebase-private/release/xyocraft2641.exe"
assert h(exe.read_bytes())==sha
phases=[
 ("cold-old-azalea","milestone-498dev-v39-old-azalea-cold-smoke",10),
 ("cold-weather","milestone-498dev-v39-weather-cold-smoke",8),
 ("cactus-natural","milestone-498dev-cactus-natural-focused",5),
 ("cracking-ice","milestone-499dev-cracking-ice-runtime-focused",14),
 ("brittle-ground","milestone-499dev-brittle-ice-ground-item-focused",4),
 ("light","milestone-498dev-cactus-natural-light-focused",21),
 ("extended","milestone-498dev-cactus-natural-extended-moody",127),
]
allraw={}
for phase,folder,n in phases:
    assert (q/f"private-rebase-{phase}-actual-exit.txt").read_text().strip()=="0"
    assert sha in (q/f"private-rebase-{phase}-actual.log").read_text()
    raw=list((root/folder).glob("*.bmp"));assert len(raw)==n,(phase,len(raw),n)
    allraw[phase]=raw
for name in ("private-brittle-ground-compare-exit.txt","private-brittle-gui-compare-exit.txt","private-rebase-full-exit.txt","profile-loaders-preflight-exit.txt","native-installed-preflight-exit.txt"):
    assert (q/name).read_text().strip()=="0",name
# Only representative actual RGB exports; all raw witnesses remain untouched for the reviewer.
selection=[
 ("cactus-natural","native-cactus-natural-north.bmp"),
 ("cactus-natural","native-cactus-natural-south.bmp"),
 ("cracking-ice","native-cracking-ice-all-four-frosted-source-ages.bmp"),
 ("cracking-ice","native-cracking-ice-all-four-brittle-source-ages.bmp"),
 ("cracking-ice","native-cracking-ice-contact-due-cleared-unstepped-control.bmp"),
 ("cracking-ice","native-cracking-ice-terminal-real-step-air.bmp"),
 ("cracking-ice","native-cracking-ice-blue-horizontal-conversion-vertical-negative.bmp"),
 ("cracking-ice","native-cracking-ice-gui-atlas-actual-item.bmp"),
 ("brittle-ground","native-ground-item-2147484457-source-pose.bmp"),
]
# Separate raw RGBA diagnostic atlas is already exported by source comparator; do not create a duplicate PNG.
atlasraw=(root/"milestone-499dev-cracking-ice-runtime-focused/native-brittle-gui-atlas.rgba").read_bytes()
n=math.isqrt(len(atlasraw)//4);assert n*n*4==len(atlasraw)
atlas=Image.open(q/"brittle-gui-source-comparison/actual-brittle-gui-atlas.png")
assert atlas.mode=="RGBA" and atlas.size==(n,n)
flipped=b"".join(atlasraw[y*n*4:(y+1)*n*4] for y in range(n-1,-1,-1))
assert atlas.tobytes()==flipped and any(0<a<255 for a in flipped[3::4])
out=q/"grouped-lossless-exports";assert not out.exists();out.mkdir()
rows=[]
for phase,name in selection:
    srcs=[f for f in allraw[phase] if f.name==name];assert len(srcs)==1,(phase,name);src=srcs[0]
    im=Image.open(src).convert("RGB");rgb=im.tobytes();dest=out/(phase+"-"+src.stem+".png");im.save(dest,compress_level=6)
    re=Image.open(dest);assert re.mode=="RGB" and re.size==im.size and re.tobytes()==rgb
    rows.append(f"{src.relative_to(root)}\t{dest.name}\t{im.width}x{im.height}\t{h(rgb)}\t{h(dest.read_bytes())}")
(out/"rgb-proof.tsv").write_text("\n".join(rows)+"\n",encoding="utf8")
(out/"rgba-atlas-proof.json").write_text(json.dumps({"candidateSha256":sha,"originalRawRGBAsha256":h(atlasraw),"originalRawOrientation":"bottom-up","decodedRGBAsha256":h(flipped),"pngSha256":h((q/"brittle-gui-source-comparison/actual-brittle-gui-atlas.png").read_bytes()),"dimensions":[n,n],"channels":4,"partialAlphaCount":sum(0<a<255 for a in flipped[3::4]),"exact":True},indent=2),encoding="utf8")
print("GROUPED_SELECTED_LOSSLESS_PASS raw",sum(map(len,allraw.values())),"selected",len(rows),"rgba exact",n,n,"candidate",sha)
