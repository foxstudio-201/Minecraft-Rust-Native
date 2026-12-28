import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.data.registries.VanillaRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.world.level.levelgen.*;
import net.minecraft.world.level.levelgen.densityfunction.*;
import net.minecraft.world.level.biome.*;
import java.io.*;
public class BiomeOracle {
 public static void main(String[] args)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
  var lookup=VanillaRegistries.createWorldLookup();
  var settings=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD).value();
  var list=MultiNoiseBiomeSourceParameterList.knownPresets().get(MultiNoiseBiomeSourceParameterList.Preset.OVERWORLD);
  try(var out=new PrintWriter(args[0])){ for(var pair:list.values()){
    var p=pair.getFirst();for(var dim:new Climate.Parameter[]{p.temperature(),p.humidity(),p.continentalness(),p.erosion(),p.depth(),p.weirdness()})out.print(dim.min()+"\t"+dim.max()+"\t");out.println(p.offset()+"\t"+pair.getSecond().identifier());
  }}
  try(var out=new PrintWriter(args[1])){for(long seed:new long[]{0,2641,-2641}){
   var state=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),seed,settings);
   var sampler=state.createClimateSampler(SamplerContext.builder().useBufferArena(new DensityBufferPool(10)).enableCaches().build());
   for(int i=0;i<1024;i++){
    int x=(i%73-36)*127,y=(i*17)%96-16,z=((i*127)%97-48)*53;
    var p=sampler.sample(x,y,z);var actual=list.findValue(p);var brute=list.findValueBruteForce(p);
    out.printf("%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%s\t%s%n",seed,x,y,z,p.temperature(),p.humidity(),p.continentalness(),p.erosion(),p.depth(),p.weirdness(),actual.identifier(),brute.identifier());
   }
  }}
 }
}
