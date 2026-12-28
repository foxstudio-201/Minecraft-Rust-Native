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
public class FullWarmMountainOreOracle{ static long key(int x,int z){return ((long)x<<32)|(z&0xffffffffL);}
 public static void main(String[] args)throws Throwable{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=net.minecraft.world.level.storage.LevelStorageSource.createDefault(java.nio.file.Path.of(args[1])).createAccess("source-ordered-ore-fixture");var srv=net.minecraft.gametest.framework.GameTestServer.create(Thread.currentThread(),acc,net.minecraft.server.packs.repository.ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=net.minecraft.gametest.framework.GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);System.out.println("stone tag="+Blocks.STONE.defaultBlockState().is(net.minecraft.tags.BlockTags.STONE_ORE_REPLACEABLES));var lookup=VanillaRegistries.createWorldLookup();var setting=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD);var settings=setting.value();long seed=2641;int cx0=64,cz0=176;var state=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),seed,settings);
  var blook=lookup.lookupOrThrow(Registries.BIOME);var biomeReg=new MappedRegistry<Biome>(Registries.BIOME,Lifecycle.stable());blook.listElements().forEach(h->biomeReg.register(h.key(),h.value(),RegistrationInfo.BUILT_IN));biomeReg.freeze();
  var palette=PalettedContainerFactory.create(biomeReg);var list=new MultiNoiseBiomeSourceParameterList(MultiNoiseBiomeSourceParameterList.Preset.OVERWORLD,blook).parameters();
  var climate=state.createClimateSampler(SamplerContext.builder().useBufferArena(new DensityBufferPool(10)).enableCaches().build());var zoom=new BiomeManager((x,y,z)->list.findValue(climate.sample(x,y,z)),BiomeManager.obfuscateSeed(seed));
  var m=NoiseBasedChunkGenerator.class.getDeclaredMethod("createFluidPicker",NoiseGeneratorSettings.class);m.setAccessible(true);var picker=(Aquifer.FluidPicker)m.invoke(null,settings);
  var base=new HashMap<ChunkPos,ProtoChunk>();var heights=new HashMap<Long,Integer>();
  for(int cx=cx0-2;cx<=cx0+3;cx++)for(int cz=cz0-2;cz<=cz0+2;cz++){int x0=cx*16,z0=cz*16;var volume=new DensityVolume(16,384,16,x0,-64,z0);var chunk=new ProtoChunk(new ChunkPos(cx,cz),UpgradeData.EMPTY,LevelHeightAccessor.create(-64,384),palette,null);
   chunk.fillBiomes(new CachedChunkBiomeResolver(chunk,(x,y,z)->biomeReg.getOrThrow(list.findValue(climate.sample(x,y,z)).unwrapKey().orElseThrow()),BiomeManager.obfuscateSeed(seed)));chunk.setPersistedStatus(net.minecraft.world.level.chunk.status.ChunkStatus.BIOMES);
   try(var noise=new NoiseChunk(state,volume,ContextMap.EMPTY,settings.noiseRouter().finalDensity(),settings.aquifers().orElseThrow(),picker)){
    var builder=new ChunkTerrainBuilder(state,noise.cachingSamplers(),noise.volumeWithBlocks(),settings.materialRule().value(),zoom,new HashSet<>(list.values().stream().map(p->p.getSecond()).toList()));
    for(int ix=0;ix<16;ix++)for(int iz=0;iz<16;iz++){var col=noise.prepareColumn(ix,iz);builder.fillColumn(chunk,col,x0+ix,z0+iz,null,noise.aquifer());}
   }
   base.put(new ChunkPos(cx,cz),chunk);
   var pos=new BlockPos.MutableBlockPos();
   for(int x=x0;x<x0+16;x++)for(int z=z0;z<z0+16;z++){int h=-64;for(int y=319;y>=-64;y--)if(Heightmap.Types.OCEAN_FLOOR_WG.isOpaque().test(chunk.getBlockState(pos.set(x,y,z)))){h=y+1;break;}heights.put(key(x,z),h);}
  }
  var bs=MultiNoiseBiomeSource.createFromPreset(lookup.lookupOrThrow(Registries.MULTI_NOISE_BIOME_SOURCE_PARAMETER_LIST).getOrThrow(MultiNoiseBiomeSourceParameterLists.OVERWORLD));
  var gen=new NoiseBasedChunkGenerator(bs,setting);var reg=lookup.lookupOrThrow(Registries.PLACED_FEATURE);var features=new PlacedFeature[]{reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace("ore_coal_upper"))).value(),reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace("ore_coal_lower"))).value(),reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace("ore_iron_upper"))).value(),reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace("ore_iron_middle"))).value(),reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace("ore_iron_small"))).value(),reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace("ore_copper_large"))).value(),reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace("ore_copper"))).value()};
  int[] origin={0,0};
  WorldGenLevel level=(WorldGenLevel)Proxy.newProxyInstance(WorldGenLevel.class.getClassLoader(),new Class[]{WorldGenLevel.class},(proxy,method,a)->{
   switch(method.getName()){
    case "getMinY":return -64;
    case "getMaxY":return 319;
    case "getHeight":if(a==null||a.length==0)return 384;return heights.getOrDefault(key((int)a[1],(int)a[2]),-64);
    case "getSectionsCount":return 24;
    case "getSectionIndex":return (((int)a[0])>>4)+4;
    case "getChunk": if(a.length>=2&&a[0] instanceof Integer)return base.get(new ChunkPos((int)a[0],(int)a[1]));break;
    case "ensureCanWrite":var p=(BlockPos)a[0];return Math.abs((p.getX()>>4)-origin[0])<=1&&Math.abs((p.getZ()>>4)-origin[1])<=1&&p.getY()>=-64&&p.getY()<=319;
    case "getBiome":return zoom.getBiome((BlockPos)a[0]);
    case "getBlockState":var q=(BlockPos)a[0];return base.get(new ChunkPos(q.getX()>>4,q.getZ()>>4)).getBlockState(q);
   }
   if(method.isDefault())return InvocationHandler.invokeDefault(proxy,method,a);
   throw new UnsupportedOperationException(method.toString());
  });
  var placer=new FeaturePlacer(level,gen);
  try(var out=new PrintWriter(args[0])){
   for(int cx:args[2].equals("forward")?new int[]{cx0-1,cx0,cx0+1,cx0+2}:new int[]{cx0,cx0+1,cx0+2,cx0-1})for(int cz=cz0-1;cz<=cz0+1;cz++){origin[0]=cx;origin[1]=cz;var r=new WorldgenRandom(new XoroshiroRandomSource(0));long d=r.setDecorationSeed(seed,cx*16,cz*16);
    var biomes=new HashSet<Holder<Biome>>();for(int bx=cx-1;bx<=cx+1;bx++)for(int bz=cz-1;bz<=cz+1;bz++)for(var section:base.get(new ChunkPos(bx,bz)).getSections())section.getBiomes().getAll(biomes::add);
    for(int i=0;i<features.length;i++){final var feature=features[i];if(biomes.stream().noneMatch(b->b.value().getGenerationSettings().hasFeature(feature)))continue;r.setFeatureSeed(d,new int[]{30,31,32,33,34,45,46}[i],6);boolean placed=placer.placeWithBiomeCheck(features[i],r,new BlockPos(cx*16,-64,cz*16));out.printf("F\t%d\t%d\t%d\t%b\t%d%n",cx,cz,i,placed,r.nextLong());}
   }
   var p=new BlockPos.MutableBlockPos();for(int cx=cx0;cx<=cx0+1;cx++)for(int x=cx*16;x<cx*16+16;x++)for(int z=cz0*16;z<cz0*16+16;z++)for(int y=-64;y<320;y++){var st=base.get(new ChunkPos(cx,cz0)).getBlockState(p.set(x,y,z));if(st.is(Blocks.IRON_ORE)||st.is(Blocks.DEEPSLATE_IRON_ORE)||st.is(Blocks.COPPER_ORE)||st.is(Blocks.DEEPSLATE_COPPER_ORE)||st.is(Blocks.COAL_ORE)||st.is(Blocks.DEEPSLATE_COAL_ORE))out.printf("B\t%d\t%d\t%d\t%s%n",x,y,z,BuiltInRegistries.BLOCK.getKey(st.getBlock()).getPath());}
  }
 System.exit(0); }
}







