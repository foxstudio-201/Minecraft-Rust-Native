import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.data.registries.VanillaRegistries;import net.minecraft.core.*;import net.minecraft.core.registries.*;import net.minecraft.resources.*;import net.minecraft.world.level.*;import net.minecraft.world.level.biome.*;import net.minecraft.world.level.chunk.*;import net.minecraft.world.level.levelgen.*;import net.minecraft.world.level.levelgen.densityfunction.*;import net.minecraft.util.context.ContextMap;import com.mojang.serialization.Lifecycle;import java.io.*;import java.util.*;
public class IcebergOracle{
 public static void main(String[]a)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var lookup=VanillaRegistries.createWorldLookup();var setting=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD);var settings=setting.value();long seed=2641;var state=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),seed,settings);
  var blook=lookup.lookupOrThrow(Registries.BIOME);var biomeReg=new MappedRegistry<Biome>(Registries.BIOME,Lifecycle.stable());blook.listElements().forEach(h->biomeReg.register(h.key(),h.value(),RegistrationInfo.BUILT_IN));biomeReg.freeze();
  var palette=PalettedContainerFactory.create(biomeReg);var list=new MultiNoiseBiomeSourceParameterList(MultiNoiseBiomeSourceParameterList.Preset.OVERWORLD,blook).parameters();
  var climate=state.createClimateSampler(SamplerContext.builder().useBufferArena(new DensityBufferPool(10)).enableCaches().build());var zoom=new BiomeManager((x,y,z)->list.findValue(climate.sample(x,y,z)),BiomeManager.obfuscateSeed(seed));
  var m=NoiseBasedChunkGenerator.class.getDeclaredMethod("createFluidPicker",NoiseGeneratorSettings.class);m.setAccessible(true);var picker=(Aquifer.FluidPicker)m.invoke(null,settings);
  var gen=new NoiseBasedChunkGenerator(MultiNoiseBiomeSource.createFromPreset(lookup.lookupOrThrow(Registries.MULTI_NOISE_BIOME_SOURCE_PARAMETER_LIST).getOrThrow(MultiNoiseBiomeSourceParameterLists.OVERWORLD)),setting);
  for(int[] co:new int[][]{{-184,432},{-183,432},{-184,433}}){int x0=co[0]*16,z0=co[1]*16;var volume=new DensityVolume(16,384,16,x0,-64,z0);
   try(var top=new PrintWriter(a[0]+"/top_"+co[0]+"_"+co[1]+".tsv")){
    for(int x=x0;x<x0+16;x++)for(int z=z0;z<z0+16;z++){var c=gen.getBaseColumn(x,z,LevelHeightAccessor.create(-64,384),state);int y=c.topBlockY();var b=zoom.getBiome(x,y+1,z);boolean frozen=b.is(Biomes.FROZEN_OCEAN)||b.is(Biomes.DEEP_FROZEN_OCEAN);top.printf("%d\t%d\t%d\t%b\t%b%n",x,z,y,frozen,b.value().shouldMeltFrozenOceanIcebergSlightly(new BlockPos(x,63,z),63));}
   }
   for(boolean full:new boolean[]{false,true}){
    var chunk=new ProtoChunk(new ChunkPos(co[0],co[1]),UpgradeData.EMPTY,LevelHeightAccessor.create(-64,384),palette,null);
    chunk.fillBiomes(new CachedChunkBiomeResolver(chunk,(x,y,z)->biomeReg.getOrThrow(list.findValue(climate.sample(x,y,z)).unwrapKey().orElseThrow()),BiomeManager.obfuscateSeed(seed)));chunk.setPersistedStatus(net.minecraft.world.level.chunk.status.ChunkStatus.BIOMES);
    try(var noise=new NoiseChunk(state,volume,ContextMap.EMPTY,settings.noiseRouter().finalDensity(),settings.aquifers().orElseThrow(),picker)){
     var builder=new ChunkTerrainBuilder(state,noise.cachingSamplers(),noise.volumeWithBlocks(),settings.materialRule().value(),zoom,new HashSet<>(list.values().stream().map(p->p.getSecond()).toList()));
     if(full)builder.fillChunk(chunk,noise,null);else for(int ix=0;ix<16;ix++)for(int iz=0;iz<16;iz++){var col=noise.prepareColumn(ix,iz);builder.fillColumn(chunk,col,x0+ix,z0+iz,null,noise.aquifer());}
    }
    var counts=new TreeMap<String,Integer>();var p=new BlockPos.MutableBlockPos();
    try(var out=new PrintWriter(a[0]+"/"+(full?"full":"pre")+"_"+co[0]+"_"+co[1]+".tsv")){for(int x=x0;x<x0+16;x++)for(int z=z0;z<z0+16;z++)for(int y=-64;y<320;y++){var b=BuiltInRegistries.BLOCK.getKey(chunk.getBlockState(p.set(x,y,z)).getBlock()).getPath();counts.merge(b,1,Integer::sum);out.println(b);}}
    System.out.println(Arrays.toString(co)+" full="+full+" "+counts);
   }
  }
 }
}

