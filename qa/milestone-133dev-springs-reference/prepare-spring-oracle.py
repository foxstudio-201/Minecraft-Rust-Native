from pathlib import Path
root=Path.cwd();prior=root/'qa/milestone-126dev-remaining-underground-reference';q=root/'qa/milestone-133dev-springs-reference'
s=(prior/'RemainingUndergroundPostOracle.java').read_text().replace('RemainingUndergroundPostOracle','SpringStageOracle')
a='  int[] origin={0,0};'
b='''  var springNames=new String[]{"spring_water","spring_lava","spring_lava_frozen"};
  var springs=new PlacedFeature[springNames.length];for(int i=0;i<springs.length;i++)springs[i]=reg.getOrThrow(ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace(springNames[i]))).value();
  var sorted=FeatureSorter.buildFeaturesPerStep(blook.listElements().map(h->h.value()).toList(),b->b.getGenerationSettings().features(),true).get(8);
  int[] springIndices=Arrays.stream(springs).mapToInt(sorted.indexMapping()).toArray();
  if(!Arrays.equals(springIndices,new int[]{0,1,2}))throw new IllegalStateException("source stage8 indices "+Arrays.toString(springIndices));
  var scheduled=new ArrayList<String>();
  int[] origin={0,0};'''
assert s.count(a)==1;s=s.replace(a,b)
a='    case "getSeaLevel":return 63;'
b='''    case "scheduleTick":if(a[1] instanceof net.minecraft.world.level.material.Fluid fluid){var p=(BlockPos)a[0];scheduled.add(String.format("S\\t%d\\t%d\\t%d\\t%d\\t%d\\t%s\\t%d",origin[0],origin[1],p.getX(),p.getY(),p.getZ(),BuiltInRegistries.FLUID.getKey(fluid).getPath(),(int)a[2]));return null;}break;
    case "getSeaLevel":return 63;'''
assert s.count(a)==1;s=s.replace(a,b)
a='''    for(int i=0;i<features.length;i++){final var feature=features[i];if(biomes.stream().noneMatch(b->b.value().getGenerationSettings().hasFeature(feature)))continue;r.setFeatureSeed(d,indices[i],6);boolean placed=placer.placeWithBiomeCheck(features[i],r,new BlockPos(cx*16,-64,cz*16));out.printf("F\\t%d\\t%d\\t%d\\t%b\\t%d%n",cx,cz,i,placed,r.nextLong());}'''
b=a+'''
    for(int i=0;i<springs.length;i++){final var feature=springs[i];if(biomes.stream().noneMatch(b->b.value().getGenerationSettings().hasFeature(feature)))continue;r.setFeatureSeed(d,springIndices[i],8);boolean placed=placer.placeWithBiomeCheck(feature,r,new BlockPos(cx*16,-64,cz*16));out.printf("R\\t%d\\t%d\\t%d\\t%b\\t%d%n",cx,cz,i,placed,r.nextLong());}
    for(String scheduledRow:scheduled)out.println(scheduledRow);scheduled.clear();'''
assert s.count(a)==1;s=s.replace(a,b)
(q/'SpringStageOracle.java').write_text(s)
# Preserve exact local source classpath, only replace local QA class source.
cp=(prior/'compile-remaining.args').read_text().splitlines()[2].strip('"')
cp=str(q).replace('\\','/')+';'+cp
(q/'compile-springs.args').write_text('-encoding UTF-8\n-classpath\n"'+cp+'"\n"'+str(q/'SpringStageOracle.java').replace('\\','/')+'"\n')
