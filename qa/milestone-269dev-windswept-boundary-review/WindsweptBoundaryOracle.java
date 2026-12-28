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
public class WindsweptBoundaryOracle{ static long key(int x,int z){return ((long)x<<32)|(z&0xffffffffL);}
 public static void main(String[] args){try{run(args);}catch(Throwable t){t.printStackTrace();System.exit(1);}} static void run(String[] args)throws Throwable{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=net.minecraft.world.level.storage.LevelStorageSource.createDefault(java.nio.file.Path.of(args[1])).createAccess("source-windswept-boundary");var srv=net.minecraft.gametest.framework.GameTestServer.create(Thread.currentThread(),acc,net.minecraft.server.packs.repository.ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=net.minecraft.gametest.framework.GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);System.out.println("stone tag="+Blocks.STONE.defaultBlockState().is(net.minecraft.tags.BlockTags.STONE_ORE_REPLACEABLES));var lookup=VanillaRegistries.createWorldLookup();var setting=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD);var settings=setting.value();long seed=2641;var state=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),seed,settings);
  var blook=lookup.lookupOrThrow(Registries.BIOME);var biomeReg=new MappedRegistry<Biome>(Registries.BIOME,Lifecycle.stable());blook.listElements().forEach(h->biomeReg.register(h.key(),h.value(),RegistrationInfo.BUILT_IN));biomeReg.freeze();
  var palette=PalettedContainerFactory.create(biomeReg);var list=new MultiNoiseBiomeSourceParameterList(MultiNoiseBiomeSourceParameterList.Preset.OVERWORLD,blook).parameters();
  var climate=state.createClimateSampler(SamplerContext.builder().useBufferArena(new DensityBufferPool(10)).enableCaches().build());var zoom=new BiomeManager((x,y,z)->list.findValue(climate.sample(x,y,z)),BiomeManager.obfuscateSeed(seed));
  var m=NoiseBasedChunkGenerator.class.getDeclaredMethod("createFluidPicker",NoiseGeneratorSettings.class);m.setAccessible(true);var picker=(Aquifer.FluidPicker)m.invoke(null,settings);
  var bs=MultiNoiseBiomeSource.createFromPreset(lookup.lookupOrThrow(Registries.MULTI_NOISE_BIOME_SOURCE_PARAMETER_LIST).getOrThrow(MultiNoiseBiomeSourceParameterLists.OVERWORLD));var gen=new NoiseBasedChunkGenerator(bs,setting);
  var context=VerticalAnchor.Context.from(gen,LevelHeightAccessor.create(-64,384));
  int ox=Integer.parseInt(args[3]), oz=Integer.parseInt(args[4]);var base=new HashMap<ChunkPos,ProtoChunk>();var heights=new HashMap<Long,Integer>();
  for(int cx=ox-2;cx<=ox+3;cx++)for(int cz=oz-2;cz<=oz+2;cz++){int x0=cx*16,z0=cz*16;var volume=new DensityVolume(16,384,16,x0,-64,z0);var chunk=new ProtoChunk(new ChunkPos(cx,cz),UpgradeData.EMPTY,LevelHeightAccessor.create(-64,384),palette,null);
   chunk.fillBiomes(new CachedChunkBiomeResolver(chunk,(x,y,z)->biomeReg.getOrThrow(list.findValue(climate.sample(x,y,z)).unwrapKey().orElseThrow()),BiomeManager.obfuscateSeed(seed)));chunk.setPersistedStatus(net.minecraft.world.level.chunk.status.ChunkStatus.BIOMES);
   try(var noise=new NoiseChunk(state,volume,ContextMap.EMPTY,settings.noiseRouter().finalDensity(),settings.aquifers().orElseThrow(),picker)){
    var builder=new ChunkTerrainBuilder(state,noise.cachingSamplers(),noise.volumeWithBlocks(),settings.materialRule().value(),zoom,new HashSet<>(list.values().stream().map(p->p.getSecond()).toList()));
    var mask=new CarvingMask(-63,312);var target=new ChunkPos(cx,cz);
    for(int dx=-8;dx<=8;dx++)for(int dz=-8;dz<=8;dz++){var origin=new ChunkPos(cx+dx,cz+dz);var biome=list.findValue(climate.sample(origin.getMinBlockX()>>2,0,origin.getMinBlockZ()>>2));int i=0;for(var h:gen.getBiomeGenerationSettings(biome).getCarvers()){var r=new WorldgenRandom(new LegacyRandomSource(0));r.setLargeFeatureSeed(seed+i,origin.x(),origin.z());if(h.value().isStartChunk(r))h.value().carve(context,r,target,origin,mask);i++;}}
    builder.fillChunk(chunk,noise,mask);
   }
   base.put(new ChunkPos(cx,cz),chunk);
   var pos=new BlockPos.MutableBlockPos();
   for(int x=x0;x<x0+16;x++)for(int z=z0;z<z0+16;z++){int h=-64;for(int y=319;y>=-64;y--)if(Heightmap.Types.OCEAN_FLOOR_WG.isOpaque().test(chunk.getBlockState(pos.set(x,y,z)))){h=y+1;break;}heights.put(key(x,z),h);}
  }
  try(var out=new PrintWriter(args[0])){out.println("x\ty\tz\tstate\tair");var pos=new BlockPos.MutableBlockPos();for(int x=14138;x<=14186;x++)for(int z=-4101;z<=-4087;z++)for(int y=60;y<=125;y++){var chunk=base.get(new ChunkPos(x>>4,z>>4));if(chunk==null)throw new IllegalStateException("Missing original source column");var b=chunk.getBlockState(pos.set(x,y,z));out.printf("%d\t%d\t%d\t%s\t%b%n",x,y,z,b,b.isAir());}}
  System.exit(0);
 }
}