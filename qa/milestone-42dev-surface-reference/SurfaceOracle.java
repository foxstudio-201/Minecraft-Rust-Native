import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.data.registries.VanillaRegistries;
import net.minecraft.core.*;
import net.minecraft.core.registries.*;
import net.minecraft.world.level.biome.*;
import net.minecraft.world.level.levelgen.*;
import net.minecraft.world.level.levelgen.densityfunction.*;
import net.minecraft.world.level.levelgen.material.*;
import java.io.*;
import java.util.*;
public class SurfaceOracle{
 public static void main(String[] args)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var lookup=VanillaRegistries.createWorldLookup();var settings=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD).value();var blook=lookup.lookupOrThrow(Registries.BIOME);var biomeList=new MultiNoiseBiomeSourceParameterList(MultiNoiseBiomeSourceParameterList.Preset.OVERWORLD,blook).parameters().values().stream().map(p->p.getSecond()).distinct().sorted(Comparator.comparing(h->h.unwrapKey().orElseThrow().identifier().toString())).toList();
  try(var out=new PrintWriter(args[0])){for(long seed:new long[]{0L,2641L,-2641L}){
   var state=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),seed,settings);var volume=new DensityVolume(16,384,16,0,-64,0);var context=SamplerContext.builder().useBufferArena(new DensityBufferPool(10)).enableCaches().build();var current=new java.util.concurrent.atomic.AtomicReference<Holder<Biome>>(biomeList.getFirst());var ctx=new MaterialRuleContext(state.materialSystem(),state,volume,state.samplersWithContext(context),(x,y,z)->current.get(),new HashSet<>(biomeList));var rule=settings.materialRule().value().compile(ctx);
   for(var biome:biomeList){current.set(biome);for(int i=0;i<512;i++){
    int x=(i%67-33)*121,z=((i*127)%83-41)*49,y=i%5==0?-64+i%6:i%5==1?-10+i%20:i%5==2?32+i%96:i%5==3?62+i%3:96+i%180;
    int above=1+(i%11)*((i%3)==0?0:1),below=1+((i*7)%9)*((i%4)==0?0:1),water=i%3==0?Integer.MIN_VALUE:63+(i%5)-2,gx=i%13-6,gz=(i*7)%13-6;
    ctx.updateXZ(x,z,gx,gz);ctx.updateY(above,below,water,y);var b=rule.tryApply(x,y,z);var name=b==null?"-":BuiltInRegistries.BLOCK.getKey(b.getBlock()).toString();
    out.printf(Locale.ROOT,"%d\t%d\t%d\t%d\t%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%016x\t%s%n",seed,x,y,z,biome.unwrapKey().orElseThrow().identifier(),above,below,water,gx,gz,ctx.surfaceDepth(),ctx.getMinSurfaceLevel(),Double.doubleToRawLongBits(ctx.getSurfaceSecondary()),name);
   }}
  }}
 }
}
