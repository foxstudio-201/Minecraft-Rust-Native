import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.data.registries.VanillaRegistries;import net.minecraft.core.*;import net.minecraft.core.registries.*;import net.minecraft.resources.*;import net.minecraft.world.level.*;import net.minecraft.world.level.biome.*;import net.minecraft.world.level.chunk.*;import net.minecraft.world.level.levelgen.*;import net.minecraft.world.level.levelgen.carver.*;import net.minecraft.world.level.levelgen.densityfunction.*;import net.minecraft.util.context.ContextMap;import com.mojang.serialization.Lifecycle;import java.io.*;import java.util.*;
public class ChunkPostProcessingExtraOracle{
 public static void main(String[]a)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=net.minecraft.world.level.storage.LevelStorageSource.createDefault(java.nio.file.Path.of(a[1])).createAccess("carver-fixture");var srv=net.minecraft.gametest.framework.GameTestServer.create(Thread.currentThread(),acc,net.minecraft.server.packs.repository.ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=net.minecraft.gametest.framework.GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);System.out.println("bedrock tag="+net.minecraft.world.level.block.Blocks.BEDROCK.defaultBlockState().is(net.minecraft.tags.BlockTags.UNCARVABLE));var lookup=VanillaRegistries.createWorldLookup();var setting=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD);var settings=setting.value();long seed=2641;var state=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),seed,settings);
  var blook=lookup.lookupOrThrow(Registries.BIOME);var biomeReg=new MappedRegistry<Biome>(Registries.BIOME,Lifecycle.stable());blook.listElements().forEach(h->biomeReg.register(h.key(),h.value(),RegistrationInfo.BUILT_IN));biomeReg.freeze();
  var palette=PalettedContainerFactory.create(biomeReg);var list=new MultiNoiseBiomeSourceParameterList(MultiNoiseBiomeSourceParameterList.Preset.OVERWORLD,blook).parameters();
  var climate=state.createClimateSampler(SamplerContext.builder().useBufferArena(new DensityBufferPool(10)).enableCaches().build());NoiseBiomeResolver resolver=(x,y,z)->list.findValue(climate.sample(x,y,z));var zoom=new BiomeManager(resolver,BiomeManager.obfuscateSeed(seed));
  var m=NoiseBasedChunkGenerator.class.getDeclaredMethod("createFluidPicker",NoiseGeneratorSettings.class);m.setAccessible(true);var picker=(Aquifer.FluidPicker)m.invoke(null,settings);
  var gen=new NoiseBasedChunkGenerator(MultiNoiseBiomeSource.createFromPreset(lookup.lookupOrThrow(Registries.MULTI_NOISE_BIOME_SOURCE_PARAMETER_LIST).getOrThrow(MultiNoiseBiomeSourceParameterLists.OVERWORLD)),setting);
  var context=VerticalAnchor.Context.from(gen,LevelHeightAccessor.create(-64,384));System.out.println(context);
  var carverReg=lookup.lookupOrThrow(Registries.CARVER);
  try(var metadata=new PrintWriter(a[0]+"/source-carver-biomes.tsv")){
   for(var b:blook.listElements().toList()){metadata.print(b.key().identifier().getPath());for(var cv:b.value().getGenerationSettings().getCarvers())metadata.print("\t"+cv.unwrapKey().orElseThrow().identifier().getPath());metadata.println();}
  }
  for(int[] co:new int[][]{{-1,0},{-12,-15},{-13,-15},{-29,27},{-30,27},{0,1},{20,-34},{21,-34},{6,7},{7,7}}){int x0=co[0]*16,z0=co[1]*16;var target=new ChunkPos(co[0],co[1]);var mask=new CarvingMask(-63,312);
   try(var out=new PrintWriter(a[0]+"/schedule_"+co[0]+"_"+co[1]+".tsv")){
    for(int dx=-8;dx<=8;dx++)for(int dz=-8;dz<=8;dz++){
     var origin=new ChunkPos(co[0]+dx,co[1]+dz);var biome=resolver.getNoiseBiome(origin.getMinBlockX()>>2,0,origin.getMinBlockZ()>>2);int i=0;
     for(var h:gen.getBiomeGenerationSettings(biome).getCarvers()){
      var r=new WorldgenRandom(new LegacyRandomSource(0));r.setLargeFeatureSeed(seed+i,origin.x(),origin.z());var carver=h.value();boolean start=carver.isStartChunk(r);boolean carved=false;if(start)carved=carver.carve(context,r,target,origin,mask);
      out.printf("%d\t%d\t%d\t%s\t%s\t%b\t%b\t%d%n",origin.x(),origin.z(),i,biome.unwrapKey().orElseThrow().identifier().getPath(),h.unwrapKey().orElseThrow().identifier().getPath(),start,carved,r.nextLong());i++;
     }
    }
   }
   int count=0;try(var out=new PrintWriter(a[0]+"/mask_"+co[0]+"_"+co[1]+".tsv")){for(int x=0;x<16;x++)for(int z=0;z<16;z++)for(int y=-64;y<320;y++)if(mask.getColumn(x,z).isCarved(y)){out.printf("%d\t%d\t%d%n",x0+x,y,z0+z);count++;}}
   System.out.println(Arrays.toString(co)+" carved="+count);
   var volume=new DensityVolume(16,384,16,x0,-64,z0);
   var chunk=new ProtoChunk(target,UpgradeData.EMPTY,LevelHeightAccessor.create(-64,384),palette,null);
   chunk.fillBiomes(new CachedChunkBiomeResolver(chunk,(x,y,z)->biomeReg.getOrThrow(resolver.getNoiseBiome(x,y,z).unwrapKey().orElseThrow()),BiomeManager.obfuscateSeed(seed)));chunk.setPersistedStatus(net.minecraft.world.level.chunk.status.ChunkStatus.BIOMES);
   try(var noise=new NoiseChunk(state,volume,ContextMap.EMPTY,settings.noiseRouter().finalDensity(),settings.aquifers().orElseThrow(),picker)){
    var builder=new ChunkTerrainBuilder(state,noise.cachingSamplers(),noise.volumeWithBlocks(),settings.materialRule().value(),zoom,new HashSet<>(list.values().stream().map(p->p.getSecond()).toList()));builder.fillChunk(chunk,noise,mask);
   }
   try(var out=new PrintWriter(a[0]+"/post_"+co[0]+"_"+co[1]+".tsv")){var post=chunk.getPostProcessing();for(int i=0;i<post.length;i++)if(post[i]!=null){for(short packed:post[i]){var pos=ProtoChunk.unpackOffsetCoordinates(packed,chunk.getSectionYFromSectionIndex(i),target);out.printf("%d\t%d\t%d\t%s%n",pos.getX(),pos.getY(),pos.getZ(),BuiltInRegistries.BLOCK.getKey(chunk.getBlockState(pos).getBlock()).getPath());}}} try(var out=new PrintWriter(a[0]+"/carved_"+co[0]+"_"+co[1]+".tsv")){var p=new BlockPos.MutableBlockPos();for(int x=x0;x<x0+16;x++)for(int z=z0;z<z0+16;z++)for(int y=-64;y<320;y++)out.println(BuiltInRegistries.BLOCK.getKey(chunk.getBlockState(p.set(x,y,z)).getBlock()).getPath());}
  }
 System.exit(0); }
}





