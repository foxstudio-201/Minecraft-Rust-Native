import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.data.registries.VanillaRegistries;import net.minecraft.core.registries.Registries;import net.minecraft.world.level.biome.*;import net.minecraft.world.level.levelgen.placement.*;import net.minecraft.resources.Identifier;import java.io.*;import java.util.*;
public class OreBiomeOracle{
 public static void main(String[]a)throws Exception{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var lookup=VanillaRegistries.createWorldLookup();var source=MultiNoiseBiomeSource.createFromPreset(lookup.lookupOrThrow(Registries.MULTI_NOISE_BIOME_SOURCE_PARAMETER_LIST).getOrThrow(MultiNoiseBiomeSourceParameterLists.OVERWORLD));var biomes=List.copyOf(source.possibleBiomes());var steps=FeatureSorter.buildFeaturesPerStep(biomes,b->b.value().getGenerationSettings().features(),true);
 var placed=lookup.lookupOrThrow(Registries.PLACED_FEATURE);String[] names={"ore_coal_upper","ore_coal_lower","ore_iron_upper","ore_iron_middle","ore_iron_small","ore_copper","ore_copper_large","ice_cave_ore_coal_upper","ice_cave_ore_coal_lower","ice_cave_ore_copper","ice_cave_ore_iron_upper","ice_cave_ore_iron_middle","ice_cave_ore_iron_small"};
 var wanted=new ArrayList<PlacedFeature>();for(String n:names)wanted.add(placed.getOrThrow(net.minecraft.resources.ResourceKey.create(Registries.PLACED_FEATURE,Identifier.withDefaultNamespace(n))).value());
 try(var o=new PrintWriter(a[0])){o.printf("V\t%d\t%d%n",biomes.size(),steps.size());
 for(int i=0;i<steps.size();i++){var step=steps.get(i);for(int j=0;j<step.features().size();j++){var feature=step.features().get(j);int id=wanted.indexOf(feature);if(id>=0)o.printf("F\t%d\t%d\t%d\t%s%n",id,i,step.indexMapping().applyAsInt(feature),names[id]);}}
 for(var b:biomes){o.printf("B\t%s",b.unwrapKey().orElseThrow().identifier().getPath());for(var f:wanted)o.printf("\t%b",b.value().getGenerationSettings().hasFeature(f));o.println();}}
 }
}
