import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.data.registries.VanillaRegistries;
import net.minecraft.core.*;
import net.minecraft.core.registries.*;
import net.minecraft.resources.*;
import net.minecraft.world.level.*;
import net.minecraft.world.level.biome.*;
import net.minecraft.world.level.block.*;
import net.minecraft.world.level.block.state.*;
import net.minecraft.world.level.chunk.*;
import net.minecraft.world.level.levelgen.*;
import net.minecraft.world.level.levelgen.densityfunction.*;
import net.minecraft.world.level.levelgen.placement.*;
import net.minecraft.util.context.ContextMap;
import com.mojang.serialization.Lifecycle;
import java.io.*;
import java.lang.reflect.*;
import java.util.*;
public class WarmMountainMaterialOracle{ static long key(int x,int z){return ((long)x<<32)|(z&0xffffffffL);}
 public static void main(String[] args)throws Throwable{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=net.minecraft.world.level.storage.LevelStorageSource.createDefault(java.nio.file.Path.of(args[1])).createAccess("source-mountain-mat-fixture");var srv=net.minecraft.gametest.framework.GameTestServer.create(Thread.currentThread(),acc,net.minecraft.server.packs.repository.ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=net.minecraft.gametest.framework.GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);System.out.println("stone tag="+Blocks.STONE.defaultBlockState().is(net.minecraft.tags.BlockTags.STONE_ORE_REPLACEABLES));var lookup=VanillaRegistries.createWorldLookup();var setting=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD);var settings=setting.value();long seed=2641;int cx0=64,cz0=176;var state=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),seed,settings);
  var blook=lookup.lookupOrThrow(Registries.BIOME);var biomeReg=new MappedRegistry<Biome>(Registries.BIOME,Lifecycle.stable());blook.listElements().forEach(h->biomeReg.register(h.key(),h.value(),RegistrationInfo.BUILT_IN));biomeReg.freeze();
  var palette=PalettedContainerFactory.create(biomeReg);var list=new MultiNoiseBiomeSourceParameterList(MultiNoiseBiomeSourceParameterList.Preset.OVERWORLD,blook).parameters();
  var climate=state.createClimateSampler(SamplerContext.builder().useBufferArena(new DensityBufferPool(10)).enableCaches().build());var zoom=new BiomeManager((x,y,z)->list.findValue(climate.sample(x,y,z)),BiomeManager.obfuscateSeed(seed));
  var m=NoiseBasedChunkGenerator.class.getDeclaredMethod("createFluidPicker",NoiseGeneratorSettings.class);m.setAccessible(true);var picker=(Aquifer.FluidPicker)m.invoke(null,settings);
  var base=new HashMap<ChunkPos,ProtoChunk>();var heights=new HashMap<Long,Integer>();
  for(int cx=cx0-2;cx<=cx0+3;cx++)for(int cz=cz0-2;cz<=cz0+2;cz++){int x0=cx*16,z0=cz*16;var volume=new DensityVolume(16,384,16,x0,-64,z0);var chunk=new ProtoChunk(new ChunkPos(cx,cz),UpgradeData.EMPTY,LevelHeightAccessor.create(-64,384),palette,null);
   chunk.fillBiomes((x,y,z)->biomeReg.getOrThrow(list.findValue(climate.sample(x,y,z)).unwrapKey().orElseThrow()));chunk.setPersistedStatus(net.minecraft.world.level.chunk.status.ChunkStatus.BIOMES);
   try(var noise=new NoiseChunk(state,volume,ContextMap.EMPTY,settings.noiseRouter().finalDensity(),settings.aquifers().orElseThrow(),picker)){
    var builder=new ChunkTerrainBuilder(state,noise.cachingSamplers(),noise.volumeWithBlocks(),settings.materialRule().value(),zoom,new HashSet<>(list.values().stream().map(p->p.getSecond()).toList()));
    for(int ix=0;ix<16;ix++)for(int iz=0;iz<16;iz++){var col=noise.prepareColumn(ix,iz);builder.fillColumn(chunk,col,x0+ix,z0+iz,null,noise.aquifer());}
   }
   base.put(new ChunkPos(cx,cz),chunk);
   var pos=new BlockPos.MutableBlockPos();
   for(int x=x0;x<x0+16;x++)for(int z=z0;z<z0+16;z++){int h=-64;for(int y=319;y>=-64;y--)if(Heightmap.Types.OCEAN_FLOOR_WG.isOpaque().test(chunk.getBlockState(pos.set(x,y,z)))){h=y+1;break;}heights.put(key(x,z),h);}
  }
  var counts=new TreeMap<String,Integer>();var pos=new BlockPos.MutableBlockPos();
  for(var row:base.entrySet()){var c=row.getKey();for(int x=c.x()*16;x<c.x()*16+16;x++)for(int z=c.z()*16;z<c.z()*16+16;z++)for(int y=-64;y<320;y++){var st=row.getValue().getBlockState(pos.set(x,y,z));counts.merge(BuiltInRegistries.BLOCK.getKey(st.getBlock()).getPath(),1,Integer::sum);}}
  System.out.println(counts);System.exit(0);
 }
}

