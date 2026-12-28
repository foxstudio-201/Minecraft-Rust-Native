import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.data.registries.VanillaRegistries;import net.minecraft.core.registries.Registries;import net.minecraft.world.level.biome.*;import java.util.*;import java.io.*;
public class VegetationOrderOracle{
 public static void main(String[]a)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var lookup=VanillaRegistries.createWorldLookup();var blook=lookup.lookupOrThrow(Registries.BIOME);var reg=lookup.lookupOrThrow(Registries.PLACED_FEATURE);
  var biomes=blook.listElements().toList();var features=reg.listElements().toList();var ids=new IdentityHashMap<Object,String>();for(var h:features)ids.put(h.value(),h.key().identifier().toString());
  var sorted=FeatureSorter.buildFeaturesPerStep(biomes.stream().map(h->h.value()).toList(),b->b.getGenerationSettings().features(),true);
  try(var out=new PrintWriter(a[0])){
    for(int step=0;step<sorted.size();step++){
      var entries=sorted.get(step).features();
      for(int i=0;i<entries.size();i++){var f=entries.get(i);var name=ids.get(f);if(name==null)throw new IllegalStateException("Feature registry identity missing");
        List<String> bs=new ArrayList<>();for(var b:biomes)if(b.value().getGenerationSettings().hasFeature(f))bs.add(b.key().identifier().toString());Collections.sort(bs);out.printf("%d\t%d\t%s\t%s%n",step,i,name,String.join(",",bs));}
    }
  }
 }
}
