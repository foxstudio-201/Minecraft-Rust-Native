import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.data.registries.VanillaRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.*;
import net.minecraft.world.level.levelgen.*;
public class CavesOracle{
 public static void main(String[] args){
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
  var lookup=VanillaRegistries.createWorldLookup();
  var settings=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD).value();
  var noises=lookup.lookupOrThrow(Registries.NOISE);
  var density=lookup.lookupOrThrow(Registries.DENSITY_FUNCTION);
  String[] names={"overworld/caves/entrances","overworld/caves/pillars","overworld/caves/spaghetti_2d","overworld/caves/spaghetti_roughness_function","overworld/caves/spaghetti_2d_thickness_modulator"};
  var fields=new net.minecraft.world.level.levelgen.densityfunction.DensityFunction[names.length];
  for(int i=0;i<names.length;i++)fields[i]=density.getOrThrow(ResourceKey.create(Registries.DENSITY_FUNCTION,Identifier.withDefaultNamespace(names[i]))).value();
  for(long seed:new long[]{0,2641,-2641}){
   var state=RandomState.createForTesting(noises,seed,settings);
   for(int i=0;i<256;i++){
    int x=(i%64-32)*127,y=((i*17)%512)-128,z=((i*127)%97-48)*53;
    for(int j=0;j<fields.length;j++){
      float v=state.sampleBlockValueUncached(fields[j],x,y,z);
      System.out.printf(java.util.Locale.ROOT,"%d\t%d\t%d\t%d\t%d\t%08x%n",seed,x,y,z,j,Float.floatToIntBits(v));
    }
   }
  }
 }
}

