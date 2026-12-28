import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.data.registries.VanillaRegistries;
import net.minecraft.core.*;
import net.minecraft.core.registries.*;
import net.minecraft.resources.*;
import net.minecraft.world.level.*;
import net.minecraft.world.level.biome.*;
import net.minecraft.world.level.chunk.*;
import net.minecraft.world.level.levelgen.*;
import net.minecraft.world.level.levelgen.densityfunction.*;
import net.minecraft.util.context.ContextMap;
import com.mojang.serialization.Lifecycle;
import java.io.*;
import java.util.*;
public class ColumnOracle{
 public static void main(String[] args)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var lookup=VanillaRegistries.createWorldLookup();var setting=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD);var settings=setting.value();var state=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),2641,settings);
  var blook=lookup.lookupOrThrow(Registries.BIOME);var biomeReg=new MappedRegistry<Biome>(Registries.BIOME,Lifecycle.stable());blook.listElements().forEach(h->biomeReg.register(h.key(),h.value(),RegistrationInfo.BUILT_IN));biomeReg.freeze();
  var palette=PalettedContainerFactory.create(biomeReg);var list=new MultiNoiseBiomeSourceParameterList(MultiNoiseBiomeSourceParameterList.Preset.OVERWORLD,blook).parameters();
  var climate=state.createClimateSampler(SamplerContext.builder().useBufferArena(new DensityBufferPool(10)).enableCaches().build());var biome=new BiomeManager((x,y,z)->list.findValue(climate.sample(x,y,z)),BiomeManager.obfuscateSeed(2641));
  var m=NoiseBasedChunkGenerator.class.getDeclaredMethod("createFluidPicker",NoiseGeneratorSettings.class);m.setAccessible(true);var picker=(Aquifer.FluidPicker)m.invoke(null,settings);
  for(int[] coord:new int[][]{{-1,0},{0,0},{0,1}}){int x0=coord[0]*16,z0=coord[1]*16;var volume=new DensityVolume(16,384,16,x0,-64,z0);var chunk=new ProtoChunk(new ChunkPos(coord[0],coord[1]),UpgradeData.EMPTY,LevelHeightAccessor.create(-64,384),palette,null);
   chunk.fillBiomes((x,y,z)->biomeReg.getOrThrow(biome.getBiome(x,y,z).unwrapKey().orElseThrow()));chunk.setPersistedStatus(net.minecraft.world.level.chunk.status.ChunkStatus.BIOMES);
   try(var noise=new NoiseChunk(state,volume,ContextMap.EMPTY,settings.noiseRouter().finalDensity(),settings.aquifers().orElseThrow(),picker)){
    var builder=new ChunkTerrainBuilder(state,noise.cachingSamplers(),noise.volumeWithBlocks(),settings.materialRule().value(),biome,new HashSet<>(list.values().stream().map(p->p.getSecond()).toList()));
    for(int ix=0;ix<16;ix++)for(int iz=0;iz<16;iz++){var col=noise.prepareColumn(ix,iz);builder.fillColumn(chunk,col,x0+ix,z0+iz,null,noise.aquifer());}
   }
   var counts=new TreeMap<String,Integer>();try(var out=new PrintWriter(args[0]+"/materials_"+coord[0]+"_"+coord[1]+".tsv")){var pos=new BlockPos.MutableBlockPos();for(int x=x0;x<x0+16;x++)for(int z=z0;z<z0+16;z++)for(int y=-64;y<320;y++) {var b=chunk.getBlockState(pos.set(x,y,z));var name=BuiltInRegistries.BLOCK.getKey(b.getBlock()).toString();var bn=biome.getBiome(x,y,z).unwrapKey().orElseThrow().identifier().toString();counts.merge(name,1,Integer::sum);out.println(name+"\t"+bn);}}
   System.out.println("actual source pre-extension chunk "+coord[0]+","+coord[1]+" materials="+counts);
  }
 }
}
