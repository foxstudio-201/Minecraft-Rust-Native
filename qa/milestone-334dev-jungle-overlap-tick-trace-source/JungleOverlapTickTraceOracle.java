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
public class JungleOverlapTickTraceOracle{ static long key(int x,int z){return ((long)x<<32)|(z&0xffffffffL);}
 static java.util.List<String> ACTIVE_TICKS=null; static java.util.Map<BlockPos,String[]> ACTIVE_WRITES=null;
 static String rng(WorldgenRandom r){try{var f=WorldgenRandom.class.getDeclaredField("randomSource");f.setAccessible(true);var x=f.get(r);f=x.getClass().getDeclaredField("randomNumberGenerator");f.setAccessible(true);var a=f.get(x);f=a.getClass().getDeclaredField("seedLo");f.setAccessible(true);long lo=f.getLong(a);f=a.getClass().getDeclaredField("seedHi");f.setAccessible(true);return Long.toUnsignedString(lo)+":"+Long.toUnsignedString(f.getLong(a));}catch(Exception e){throw new RuntimeException(e);}}
 static boolean trace(PlacedFeature pf,PlacementContext ctx,WorldgenRandom r,BlockPos p,int i,java.io.PrintWriter tr){if(i==pf.placement().size()){String b=ctx.level().getBlockState(p).toString(),below=ctx.level().getBlockState(p.below()).toString(),before=rng(r);int first=ACTIVE_TICKS.size();ACTIVE_WRITES=new java.util.LinkedHashMap<>();boolean ok=pf.feature().value().place(ctx.level(),ctx.generator(),r,p);var writes=ACTIVE_WRITES;ACTIVE_WRITES=null;tr.printf("F\t%d\t%d\t%d\t%s\t%s\t%s\t%b\t%s%n",p.getX(),p.getY(),p.getZ(),b,below,before,ok,rng(r));tr.printf("N\t%d\t%d%n",ACTIVE_TICKS.size()-first,writes.size());for(int n=first;n<ACTIVE_TICKS.size();n++)tr.println(ACTIVE_TICKS.get(n));for(var e:writes.entrySet()){var a=e.getKey();tr.printf("W\t%d\t%d\t%d\t%s\t%s%n",a.getX(),a.getY(),a.getZ(),e.getValue()[0],e.getValue()[1]);}return ok;}var list=new java.util.ArrayList<BlockPos>();pf.placement().get(i).modify(ctx,r,p,q->list.add(q.immutable()));if(i==1)for(var q:list)tr.printf("P\t%d\t%d\t%d\t%s%n",q.getX(),q.getY(),q.getZ(),rng(r));boolean any=false;for(var q:list)any|=trace(pf,ctx,r,q,i+1,tr);return any;} public static void main(String[] args){try{run(args);}catch(Throwable t){t.printStackTrace();System.exit(1);}} static void run(String[] args)throws Throwable{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=net.minecraft.world.level.storage.LevelStorageSource.createDefault(java.nio.file.Path.of(args[1])).createAccess("source-jungle-combined");var srv=net.minecraft.gametest.framework.GameTestServer.create(Thread.currentThread(),acc,net.minecraft.server.packs.repository.ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=net.minecraft.gametest.framework.GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);System.out.println("stone tag="+Blocks.STONE.defaultBlockState().is(net.minecraft.tags.BlockTags.STONE_ORE_REPLACEABLES));var lookup=VanillaRegistries.createWorldLookup();var setting=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD);var settings=setting.value();long seed=2641;var state=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),seed,settings);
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
  var reg=lookup.lookupOrThrow(Registries.PLACED_FEATURE);
  String[] names={"ore_dirt","ore_gravel","ore_granite_upper","ore_granite_lower","ore_diorite_upper","ore_diorite_lower","ore_andesite_upper","ore_andesite_lower","ore_tuff","ice_cave_ore_coal_upper","ice_cave_ore_coal_lower","ice_cave_ore_iron_upper","ice_cave_ore_iron_middle","ice_cave_ore_iron_small","ice_cave_ore_gold","ice_cave_ore_gold_lower","ice_cave_ore_redstone","ice_cave_ore_redstone_lower","ice_cave_ore_diamond","ice_cave_ore_diamond_medium","ice_cave_ore_diamond_large","ice_cave_ore_diamond_buried","ice_cave_ore_lapis","ice_cave_ore_lapis_buried","ice_cave_ore_copper","ice_cave_ore_gravel","ice_cave_ore_diorite_upper","ice_cave_ore_diorite_lower","ice_cave_ore_andesite_upper","ice_cave_ore_andesite_lower","ore_coal_upper","ore_coal_lower","ore_iron_upper","ore_iron_middle","ore_iron_small","ore_gold","ore_gold_lower","ore_redstone","ore_redstone_lower","ore_diamond","ore_diamond_medium","ore_diamond_large","ore_diamond_buried","ore_lapis","ore_lapis_buried","ore_copper_large","ore_copper","underwater_magma","ore_clay","ore_gold_extra","disk_grass","disk_sand","disk_clay","disk_gravel","ore_emerald"};
  int[] indices={0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54};
  var features=new PlacedFeature[names.length];for(int i=0;i<names.length;i++)features[i]=reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace(names[i]))).value();
  var springNames=new String[]{"spring_water","spring_lava","spring_lava_frozen"};
  var springs=new PlacedFeature[springNames.length];for(int i=0;i<springs.length;i++)springs[i]=reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace(springNames[i]))).value();
  var sorted=FeatureSorter.buildFeaturesPerStep(blook.listElements().map(h->h.value()).toList(),b->b.getGenerationSettings().features(),true).get(8);
  int[] springIndices=Arrays.stream(springs).mapToInt(sorted.indexMapping()).toArray();
  if(!Arrays.equals(springIndices,new int[]{0,1,2}))throw new IllegalStateException("source stage8 indices "+Arrays.toString(springIndices));
  String[] decorationNames={"snow_layers","ice_crystals"};
  var decoration=new PlacedFeature[decorationNames.length];for(int i=0;i<decorationNames.length;i++)decoration[i]=reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace(decorationNames[i]))).value();
  var order7=FeatureSorter.buildFeaturesPerStep(bs.possibleBiomes().stream().map(h->h.value()).toList(),b->b.getGenerationSettings().features(),true).get(7);
  int[] decorationIndices=Arrays.stream(decoration).mapToInt(order7.indexMapping()).toArray();
  System.out.println("Overworld stage7 decoration_indices="+Arrays.toString(decorationIndices));
  var cluster=reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace("dripstone_cluster"))).value();var pointed=reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace("pointed_dripstone"))).value();int clusterIndex=order7.indexMapping().applyAsInt(cluster),pointedIndex=order7.indexMapping().applyAsInt(pointed);System.out.println("Overworld stage7 cluster="+clusterIndex+" pointed="+pointedIndex);
  var scheduled=new ArrayList<String>();var regionFactory=state.getOrCreateRandomFactory(Identifier.withDefaultNamespace("worldgen_region_random"));net.minecraft.util.RandomSource[] region={null};
  int[] origin={0,0};
  var hives=new HashMap<BlockPos,net.minecraft.world.level.block.entity.BeehiveBlockEntity>();var leafTicks=new ArrayList<String>();final boolean[] lichenPhase={false};final int[] heightChecks={0,0};
  WorldGenLevel level=(WorldGenLevel)Proxy.newProxyInstance(WorldGenLevel.class.getClassLoader(),new Class[]{WorldGenLevel.class},(proxy,method,a)->{
   switch(method.getName()){
    case "getMinY":return -64;
    case "getMaxY":return 319;
    case "getHeight":if(a==null||a.length==0)return 384;int hx,hz;if(a.length==2&&a[1] instanceof BlockPos bp){hx=bp.getX();hz=bp.getZ();}else{hx=(int)a[1];hz=(int)a[2];}int oldH=heights.getOrDefault(key(hx,hz),-64);if(!lichenPhase[0])return oldH;var hChunk=base.get(new ChunkPos(hx>>4,hz>>4));var hPos=new BlockPos.MutableBlockPos();int currentH=-64;for(int hy=319;hy>=-64;hy--)if(((Heightmap.Types)a[0]).isOpaque().test(hChunk.getBlockState(hPos.set(hx,hy,hz)))){currentH=hy+1;break;}heightChecks[0]++;if(currentH!=oldH)heightChecks[1]++;return currentH;
    case "getSectionsCount":return 24;
    case "getSectionIndex":return (((int)a[0])>>4)+4;
    case "getChunk": if(a.length>=2&&a[0] instanceof Integer)return base.get(new ChunkPos((int)a[0],(int)a[1]));break;
    case "ensureCanWrite":var p=(BlockPos)a[0];return Math.abs((p.getX()>>4)-origin[0])<=1&&Math.abs((p.getZ()>>4)-origin[1])<=1&&p.getY()>=-64&&p.getY()<=319;
    case "getBiome":return zoom.getBiome((BlockPos)a[0]);
    case "getBlockState":var q=(BlockPos)a[0];return base.get(new ChunkPos(q.getX()>>4,q.getZ()>>4)).getBlockState(q);
    case "getFluidState":var fluid=(BlockPos)a[0];return base.get(new ChunkPos(fluid.getX()>>4,fluid.getZ()>>4)).getFluidState(fluid);
    case "isStateAtPosition":var sp=(BlockPos)a[0];return ((java.util.function.Predicate<BlockState>)a[1]).test(base.get(new ChunkPos(sp.getX()>>4,sp.getZ()>>4)).getBlockState(sp));
    case "isFluidAtPosition":var fp=(BlockPos)a[0];return ((java.util.function.Predicate<net.minecraft.world.level.material.FluidState>)a[1]).test(base.get(new ChunkPos(fp.getX()>>4,fp.getZ()>>4)).getFluidState(fp));
    case "getBlockEntity":if(a.length==2)return Optional.ofNullable(hives.get(a[0]));return hives.get(a[0]);case "getLevel":return srv.overworld();case "getRandom":return region[0];
    case "setBlock":var pos=(BlockPos)a[0];if(Math.abs((pos.getX()>>4)-origin[0])>1||Math.abs((pos.getZ()>>4)-origin[1])>1||pos.getY()<-64||pos.getY()>319)return false;
     var chunk=base.get(new ChunkPos(pos.getX()>>4,pos.getZ()>>4));var placedState=(BlockState)a[1];if(placedState.is(Blocks.BEE_NEST))hives.put(pos.immutable(),new net.minecraft.world.level.block.entity.BeehiveBlockEntity(pos.immutable(),placedState));else hives.remove(pos);if(ACTIVE_WRITES!=null){var prior=ACTIVE_WRITES.get(pos);String first=prior==null?chunk.getBlockState(pos).toString():prior[0];ACTIVE_WRITES.put(pos.immutable(),new String[]{first,placedState.toString()});}return chunk.setBlockState(pos,placedState,(int)a[2])!=null;
    case "scheduleTick":if(a[1] instanceof net.minecraft.world.level.material.Fluid scheduledFluid){var scheduledPos=(BlockPos)a[0];scheduled.add(String.format("S\t%d\t%d\t%d\t%d\t%d\t%s\t%d",origin[0],origin[1],scheduledPos.getX(),scheduledPos.getY(),scheduledPos.getZ(),BuiltInRegistries.FLUID.getKey(scheduledFluid).getPath(),(int)a[2]));return null;}if(a[1] instanceof Block scheduledBlock){var leafPos=(BlockPos)a[0];leafTicks.add(String.format("Q\t%d\t%d\t%d\t%d\t%d\t%s\t%d",origin[0],origin[1],leafPos.getX(),leafPos.getY(),leafPos.getZ(),BuiltInRegistries.BLOCK.getKey(scheduledBlock).getPath(),(int)a[2]));return null;}break;
    case "getSeaLevel":return 63;case "getBrightness":return 0;

   }
   if(method.isDefault())return InvocationHandler.invokeDefault(proxy,method,a);
   throw new UnsupportedOperationException(method.toString());
  });
  var large=reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace("large_dripstone"))).value();var sorted2=FeatureSorter.buildFeaturesPerStep(bs.possibleBiomes().stream().map(h->h.value()).toList(),b->b.getGenerationSettings().features(),true).get(2);int largeIndex=sorted2.indexMapping().applyAsInt(large);if(largeIndex!=4)throw new IllegalStateException("Unexpected large index "+largeIndex);
  var freeze=reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace("freeze_top_layer"))).value();var sorted10=FeatureSorter.buildFeaturesPerStep(bs.possibleBiomes().stream().map(h->h.value()).toList(),b->b.getGenerationSettings().features(),true).get(10);int freezeIndex=sorted10.indexMapping().applyAsInt(freeze);System.out.println("Overworld stage10 freeze="+freezeIndex);if(freezeIndex!=0)throw new IllegalStateException("Unexpected freeze index "+freezeIndex);
var lichen=reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace("glow_lichen"))).value();var sorted9=FeatureSorter.buildFeaturesPerStep(blook.listElements().map(h->h.value()).toList(),b->b.getGenerationSettings().features(),true).get(9);if(sorted9.indexMapping().applyAsInt(lichen)!=2)throw new IllegalStateException("Unexpected lichen index");
  String[] grassNames={"patch_grass_meadow","patch_grass_plain","patch_grass_savanna","patch_grass_normal","patch_grass_forest","patch_grass_badlands","patch_tall_grass","patch_tall_grass_2","patch_grass_taiga","patch_grass_taiga_2","patch_large_fern","patch_grass_jungle","trees_plains","birch_tall","trees_birch","trees_old_growth_pine_taiga","trees_old_growth_spruce_taiga","trees_taiga","trees_grove","trees_snowy","trees_windswept_hills","trees_flower_forest","flower_forest_flowers","flower_flower_forest","pale_moss_patch","lush_caves_vegetation","lush_caves_ceiling_vegetation","spore_blossom","cave_vines","classic_vines_cave_feature","rooted_azalea_tree","lush_caves_clay","patch_sugar_cane","patch_sugar_cane_badlands","patch_sugar_cane_desert","patch_sugar_cane_swamp","patch_cactus_decorated","patch_cactus_desert","patch_dead_bush","patch_dead_bush_2","patch_dead_bush_badlands","patch_dry_grass_badlands","patch_dry_grass_desert","trees_savanna","trees_windswept_savanna","bamboo_light","trees_jungle","trees_sparse_jungle"};var grasses=new PlacedFeature[grassNames.length];for(int i=0;i<grassNames.length;i++)grasses[i]=reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace(grassNames[i]))).value();var over9=FeatureSorter.buildFeaturesPerStep(bs.possibleBiomes().stream().map(h->h.value()).toList(),b->b.getGenerationSettings().features(),true).get(9);int[] grassIndices=Arrays.stream(grasses).mapToInt(over9.indexMapping()).toArray();System.out.println("Overworld stage9 grass_indices="+Arrays.toString(grassIndices));int lichenIndex=over9.indexMapping().applyAsInt(lichen);System.out.println("Overworld stage9 lichen_index="+lichenIndex);if(lichenIndex>=Arrays.stream(grassIndices).min().orElseThrow())throw new IllegalStateException("Source lichen must be merged with grass order");var grassOrder=java.util.stream.IntStream.range(0,grasses.length).boxed().sorted(java.util.Comparator.comparingInt(i->grassIndices[i])).toList();
  var placer=new FeaturePlacer(level,gen);
  try(var out=new PrintWriter(args[0])){
   var before=new HashMap<ChunkPos,String[]>();var pp=new BlockPos.MutableBlockPos();
   for(int cx=ox;cx<=ox+1;cx++){var arr=new String[16*16*384];int k=0;var chunk=base.get(new ChunkPos(cx,oz));for(int x=cx*16;x<cx*16+16;x++)for(int z=oz*16;z<oz*16+16;z++)for(int y=-64;y<320;y++)arr[k++]=BuiltInRegistries.BLOCK.getKey(chunk.getBlockState(pp.set(x,y,z)).getBlock()).getPath();before.put(new ChunkPos(cx,oz),arr);}

   var postBefore=new HashMap<ChunkPos,int[]>();for(int cx=ox;cx<=ox+1;cx++){var chunk=base.get(new ChunkPos(cx,oz));var listPost=chunk.getPostProcessing();int[] counts=new int[listPost.length];for(int j=0;j<listPost.length;j++)counts[j]=listPost[j]==null?0:listPost[j].size();postBefore.put(new ChunkPos(cx,oz),counts);}
   for(int cx:args[2].equals("forward")?new int[]{ox-1,ox,ox+1,ox+2}:new int[]{ox,ox+1,ox+2,ox-1})for(int cz=oz-1;cz<=oz+1;cz++){origin[0]=cx;origin[1]=cz;region[0]=regionFactory.at(new BlockPos(cx*16,0,cz*16));var r=new WorldgenRandom(new XoroshiroRandomSource(0));long d=r.setDecorationSeed(seed,cx*16,cz*16);
    var biomes=new HashSet<Holder<Biome>>();for(int bx=cx-1;bx<=cx+1;bx++)for(int bz=cz-1;bz<=cz+1;bz++)for(var section:base.get(new ChunkPos(bx,bz)).getSections())section.getBiomes().getAll(biomes::add);
    if(biomes.stream().anyMatch(b->b.value().getGenerationSettings().hasFeature(large))){r.setFeatureSeed(d,largeIndex,2);lichenPhase[0]=true;boolean placed=placer.placeWithBiomeCheck(large,r,new BlockPos(cx*16,-64,cz*16));lichenPhase[0]=false;out.printf("G\t%d\t%d\t%b\t%d%n",cx,cz,placed,r.nextLong());}
    for(int i=0;i<features.length;i++){final var feature=features[i];if(biomes.stream().noneMatch(b->b.value().getGenerationSettings().hasFeature(feature)))continue;r.setFeatureSeed(d,indices[i],6);boolean placed=placer.placeWithBiomeCheck(features[i],r,new BlockPos(cx*16,-64,cz*16));out.printf("F\t%d\t%d\t%d\t%b\t%d%n",cx,cz,i,placed,r.nextLong());}
    for(int i=0;i<decoration.length;i++){final var feature=decoration[i];if(biomes.stream().noneMatch(b->b.value().getGenerationSettings().hasFeature(feature)))continue;r.setFeatureSeed(d,decorationIndices[i],7);boolean placed=placer.placeWithBiomeCheck(feature,r,new BlockPos(cx*16,-64,cz*16));out.printf("I\t%d\t%d\t%d\t%d\t%b\t%d%n",cx,cz,i,decorationIndices[i],placed,r.nextLong());}
    if(biomes.stream().anyMatch(b->b.value().getGenerationSettings().hasFeature(cluster))){r.setFeatureSeed(d,clusterIndex,7);lichenPhase[0]=true;boolean placed=placer.placeWithBiomeCheck(cluster,r,new BlockPos(cx*16,-64,cz*16));lichenPhase[0]=false;out.printf("C\t%d\t%d\t%d\t%b\t%d%n",cx,cz,clusterIndex,placed,r.nextLong());}
    if(biomes.stream().anyMatch(b->b.value().getGenerationSettings().hasFeature(pointed))){r.setFeatureSeed(d,pointedIndex,7);lichenPhase[0]=true;boolean placed=placer.placeWithBiomeCheck(pointed,r,new BlockPos(cx*16,-64,cz*16));lichenPhase[0]=false;out.printf("T\t%d\t%d\t%d\t%b\t%d%n",cx,cz,pointedIndex,placed,r.nextLong());}
    for(int i=0;i<springs.length;i++){final var feature=springs[i];if(biomes.stream().noneMatch(b->b.value().getGenerationSettings().hasFeature(feature)))continue;r.setFeatureSeed(d,springIndices[i],8);boolean placed=placer.placeWithBiomeCheck(feature,r,new BlockPos(cx*16,-64,cz*16));out.printf("R\t%d\t%d\t%d\t%b\t%d%n",cx,cz,i,placed,r.nextLong());}
    if(biomes.stream().anyMatch(b->b.value().getGenerationSettings().hasFeature(lichen))){r.setFeatureSeed(d,lichenIndex,9);lichenPhase[0]=true;boolean placed=placer.placeWithBiomeCheck(lichen,r,new BlockPos(cx*16,-64,cz*16));lichenPhase[0]=false;out.printf("L\t%d\t%d\t%b\t%d%n",cx,cz,placed,r.nextLong());}
    for(int i:grassOrder){final var feature=grasses[i];if(biomes.stream().noneMatch(b->b.value().getGenerationSettings().hasFeature(feature)))continue;r.setFeatureSeed(d,grassIndices[i],9);lichenPhase[0]=true;boolean placed;if(i==46&&cx==107&&cz==44){try(var tr=new java.io.PrintWriter(args[0]+".trace.tsv")){ACTIVE_TICKS=leafTicks;placed=trace(feature,new PlacementContext(level,gen,Optional.of(feature)),r,new BlockPos(cx*16,-64,cz*16),0,tr);}}else placed=placer.placeWithBiomeCheck(feature,r,new BlockPos(cx*16,-64,cz*16));lichenPhase[0]=false;out.printf("V\t%d\t%d\t%d\t%d\t%b\t%d%n",cx,cz,i,grassIndices[i],placed,r.nextLong());}
    if(biomes.stream().anyMatch(b->b.value().getGenerationSettings().hasFeature(freeze))){r.setFeatureSeed(d,freezeIndex,10);lichenPhase[0]=true;boolean placed=placer.placeWithBiomeCheck(freeze,r,new BlockPos(cx*16,-64,cz*16));lichenPhase[0]=false;out.printf("Z\t%d\t%d\t%d\t%b\t%d%n",cx,cz,freezeIndex,placed,r.nextLong());}
    out.printf("M\t%d\t%d\t%d%n",cx,cz,region[0].nextLong());for(String scheduledRow:scheduled)out.println(scheduledRow);scheduled.clear();for(String row:leafTicks)out.println(row);leafTicks.clear();
   }
   for(int cx=ox;cx<=ox+1;cx++){var chunk=base.get(new ChunkPos(cx,oz));var listPost=chunk.getPostProcessing();var beforePost=postBefore.get(new ChunkPos(cx,oz));for(int sec=0;sec<listPost.length;sec++){var listP=listPost[sec];if(listP==null)continue;for(int j=beforePost[sec];j<listP.size();j++){var mark=ProtoChunk.unpackOffsetCoordinates(listP.getShort(j),sec-4,new ChunkPos(cx,oz));out.printf("P\t%d\t%d\t%d%n",mark.getX(),mark.getY(),mark.getZ());}}}
   var p=new BlockPos.MutableBlockPos();for(int cx=ox;cx<=ox+1;cx++){var arr=before.get(new ChunkPos(cx,oz));int k=0;for(int x=cx*16;x<cx*16+16;x++)for(int z=oz*16;z<oz*16+16;z++)for(int y=-64;y<320;y++){var st=base.get(new ChunkPos(cx,oz)).getBlockState(p.set(x,y,z));var name=BuiltInRegistries.BLOCK.getKey(st.getBlock()).getPath();if(name.equals("snow")||name.equals("ice_crystal")||name.equals("glow_lichen")||name.equals("pointed_dripstone")||name.equals("tall_grass")||name.equals("lilac")||name.equals("rose_bush")||name.equals("peony")||name.equals("large_fern")||name.equals("azalea_leaves")||name.equals("flowering_azalea_leaves")||name.equals("hanging_roots")||name.equals("sugar_cane")||name.equals("cactus")||name.equals("small_dripleaf")||name.equals("big_dripleaf")||name.equals("big_dripleaf_stem")||name.equals("oak_leaves")||name.equals("oak_log")||name.equals("birch_log")||name.equals("birch_leaves")||name.equals("spruce_log")||name.equals("spruce_leaves")||name.equals("acacia_log")||name.equals("acacia_leaves")||name.equals("jungle_log")||name.equals("jungle_leaves")||name.equals("cocoa")||name.equals("bamboo")||name.equals("vine")||name.equals("bee_nest")||name.equals("pale_moss_carpet")||name.equals("cave_vines")||name.equals("cave_vines_plant")||(st.hasProperty(net.minecraft.world.level.block.SnowyBlock.SNOWY)&&st.getValue(net.minecraft.world.level.block.SnowyBlock.SNOWY)))name=st.toString();var old=arr[k++];if(!name.equals(old))out.printf("B\t%d\t%d\t%d\t%s\t%s%n",x,y,z,old,name);if(hives.containsKey(p)){var hive=hives.get(p);var getter=net.minecraft.world.level.block.entity.BeehiveBlockEntity.class.getDeclaredMethod("getBees");getter.setAccessible(true);var bees=(java.util.List<net.minecraft.world.level.block.entity.BeehiveBlockEntity.Occupant>)getter.invoke(hive);out.printf("H\t%d\t%d\t%d\t%d",x,y,z,bees.size());for(var bee:bees)out.printf("\t%d,%d",bee.ticksInHive(),bee.minTicksInHive());out.println();}}}
  }
 System.out.printf("lichen height queries=%d changed=%d%n",heightChecks[0],heightChecks[1]);System.exit(0); }
}


























