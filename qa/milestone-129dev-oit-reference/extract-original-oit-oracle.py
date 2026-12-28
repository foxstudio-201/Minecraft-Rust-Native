from pathlib import Path
from zipfile import ZipFile
from hashlib import sha1
p=Path(r'C:\Users\user\AppData\Local\XyoLauncher\shared\versions\26.4.1\26.4.1.jar')
assert sha1(p.read_bytes()).hexdigest().upper()=='C51EE711A01FE08367403248F57AB6BE85B372AC'
with ZipFile(p) as z:
 def get(name):return z.read('assets/minecraft/shaders/'+name).decode()
 def body(s,start,end):return s[s.index(start):s.index(end,s.index(start))]
 common=body(get('include/oit_common.glsl'),'const float OIT_FULLY_OPAQUE_ALPHA','#endif\n')
 # End marker inside device depth ifdef; keep entire source function definitions.
 source=get('include/oit_common.glsl');common=source[source.index('const float OIT_FULLY_OPAQUE_ALPHA'):source.rindex('#endif')]
 common=common.replace('ProjMat[3][2]','projectionDepth.y').replace('ProjMat[2][2]','projectionDepth.x')
 norm=body(get('include/oit_depth_sample.glsl'),'const float OIT_HIGH_PRECISION_DEPTH_THRESHOLD','#endif\n')
 bounds=body(get('include/oit_depth_bounds.glsl'),'void calculateDepthBounds','#endif')
 add=get('include/oit_add_transmittance.glsl');add=add[add.index('void addTransmittance'):add.rindex('#endif')]
 sample=get('include/oit_sample.glsl');sample=sample[sample.index('float sampleAbsorbance'):sample.rindex('#endif')]
 comp=get('core/oit_composite.fsh');comp=comp[comp.index('void main()'):]
 comp=comp.replace('void main()','void originalComposite()').replace('gl_FragDepth = closestBoundDeviceDepth;','')
 glsl='''#version 330 compatibility
#define OIT_NUMBER_OF_DEPTH_BINS 8
#define OIT_TRANSMITTANCE_TARGET_COUNT 2
#define OIT_ACCUMULATE
#define subpassLoad(X) (X)
uniform vec2 projectionDepth;
uniform int layerCount;
uniform vec4 layerColor[6];
uniform float layerDepth[6];
uniform vec3 background;
vec4 DepthBoundsSampler, Bins0, Bins1, AccumulateSampler;
vec4 fragColor;
vec4 bins[2];
out vec4 outColor;
'''+common+norm+bounds+add+sample+comp+'''
void main(){
 vec4 raw=vec4(-3.4028235E38,0,0,0);
 for(int i=0;i<layerCount;i++){if(layerColor[i].a<0.01)continue;calculateDepthBounds(layerDepth[i],layerColor[i].a);raw=max(raw,fragColor);}
 DepthBoundsSampler=vec4(raw.r,min(raw.g,deviceToLinearDepth(raw.a)),raw.b,raw.a);
 Bins0=vec4(0);Bins1=vec4(0);
 for(int i=0;i<layerCount;i++){if(layerDepth[i]<raw.a)continue;addTransmittance(1.0-layerColor[i].a,layerDepth[i]);Bins0+=bins[0];Bins1+=bins[1];}
 AccumulateSampler=vec4(0);
 for(int i=0;i<layerCount;i++){if(layerDepth[i]<raw.a)continue;AccumulateSampler+=sampleColorForAccumulation(layerColor[i],layerDepth[i]);}
 originalComposite();outColor=vec4(fragColor.rgb+background*(1.0-fragColor.a),1.0);
}
'''
 # Original compiled oracle text lives only in local QA generated from the verified client, never staged to Git.
 Path('qa/milestone-129dev-oit-reference/original-oit-oracle.glsl').write_text(glsl)
