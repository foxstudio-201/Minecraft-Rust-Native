import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.data.registries.VanillaRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.Identifier;
import net.minecraft.world.level.levelgen.*;
import net.minecraft.world.level.levelgen.densityfunction.*;
import net.minecraft.world.level.block.Blocks;
import java.io.*;
public class AquiferOracle {
 static int classify(net.minecraft.world.level.block.state.BlockState b){if(b==null)return 1;if(b.is(Blocks.WATER))return 2;if(b.is(Blocks.LAVA))return 3;if(b.isAir())return 0;throw new IllegalStateException("unexpected "+b);}
 public static void main(String[] args)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var lookup=VanillaRegistries.createWorldLookup();var settings=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD).value();var state=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),2641,settings);
  var factory=state.getOrCreateRandomFactory(Identifier.withDefaultNamespace("aquifer"));
  var m=NoiseBasedChunkGenerator.class.getDeclaredMethod("createFluidPicker",NoiseGeneratorSettings.class);m.setAccessible(true);var picker=(Aquifer.FluidPicker)m.invoke(null,settings);
  int[][] candidates=args.length>1?new int[][]{{0,1},{0,0},{-1,0}}:new int[][]{{-1,0},{0,0},{0,1},{6,7},{7,7},{-13,-15},{-12,-15},{20,-34},{21,-34},{-30,27},{-29,27}};
  for(var coord:candidates){int x0=coord[0]*16,z0=coord[1]*16; var volume=new DensityVolume(16,384,16,x0,-64,z0);var context=SamplerContext.builder().useBufferArena(new DensityBufferPool(10)).enableCaches().build();var a=settings.aquifers().orElseThrow().create(state.samplersWithContext(context),factory,volume,picker);var sampler=state.getSampler(settings.noiseRouter().finalDensity());var buf=DensityBuffer.createUnpooled(volume.size());sampler.sampleVolume(context,buf,volume);int[] c=new int[4];int dry=0,localWater=0,localLava=0,barriers=0;
   try(var out=new DataOutputStream(new BufferedOutputStream(new FileOutputStream(args[0]+"/chunk_"+coord[0]+"_"+coord[1]+".bin")))){out.writeInt(x0);out.writeInt(z0);for(int x=0;x<16;x++)for(int z=0;z<16;z++)for(int y=-64;y<320;y++){float density=buf.get(volume.indexUnchecked(x,y+64,z));int type=classify(a.computeSubstance(x+x0,y,z+z0,density));out.writeFloat(density);out.writeByte(type);out.writeBoolean(a.shouldScheduleFluidUpdate());c[type]++;if(type==0&&y<63&&y>=-54)dry++;if(type==2&&y>=63)localWater++;if(type==3&&y>=-54)localLava++;if(type==1&&density<=0)barriers++;}}
   System.out.printf("chunk %d %d air=%d solid=%d water=%d lava=%d dryBelowSea=%d waterAboveSea=%d lavaAboveGlobal=%d barriers=%d%n",coord[0],coord[1],c[0],c[1],c[2],c[3],dry,localWater,localLava,barriers);
  }
 }
}
