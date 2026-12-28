import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.data.registries.VanillaRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.world.level.levelgen.*;
import net.minecraft.world.level.levelgen.densityfunction.*;
import java.io.*;
public class VolumeOracle{
 public static void main(String[] args)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
  var lookup=VanillaRegistries.createWorldLookup();
  var settings=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD).value();
  var state=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),2641,settings);
  var sampler=state.getSampler(settings.noiseRouter().finalDensity());
  var arena=new DensityBufferPool(10);
  var context=SamplerContext.builder().useBufferArena(arena).enableCaches().build();
  int minX=-16,minY=-64,minZ=-16,nx=32,ny=384,nz=32;
  var volume=new DensityVolume(nx,ny,nz,minX,minY,minZ);
  var buf=DensityBuffer.createUnpooled(volume.size());
  sampler.sampleVolume(context,buf,volume);
  try(var out=new DataOutputStream(new BufferedOutputStream(new FileOutputStream(args[0])))){
   out.writeInt(minX);out.writeInt(minY);out.writeInt(minZ);out.writeInt(nx);out.writeInt(ny);out.writeInt(nz);
   int solid=0;
   for(int x=0;x<nx;x++)for(int z=0;z<nz;z++)for(int y=0;y<ny;y++){
    float v=buf.get(volume.indexUnchecked(x,y,z));out.writeInt(Float.floatToRawIntBits(v));if(v>0)solid++;
   }
   System.out.println("source_bulk_volume="+volume.size()+" solid="+solid+" air_or_fluid="+(volume.size()-solid));
  }
 }
}
