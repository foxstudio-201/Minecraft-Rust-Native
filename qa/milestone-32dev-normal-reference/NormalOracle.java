import java.util.zip.ZipFile;
import java.io.InputStreamReader;
import com.google.gson.JsonParser;
import com.mojang.serialization.JsonOps;
import net.minecraft.world.level.levelgen.XoroshiroRandomSource;
import net.minecraft.world.level.levelgen.synth.NormalNoise;
public class NormalOracle{
 public static void main(String[] args)throws Exception{
   try(var jar=new ZipFile(args[0])){
    var names=jar.stream().map(e->e.getName()).filter(n->n.startsWith("data/minecraft/worldgen/noise/")&&n.endsWith(".json")).sorted().toList();
    for(String path:names){
     var json=JsonParser.parseReader(new InputStreamReader(jar.getInputStream(jar.getEntry(path)),java.nio.charset.StandardCharsets.UTF_8));
     var profile=NormalNoise.DIRECT_CODEC.parse(JsonOps.INSTANCE,json).getOrThrow();
     var name=path.substring("data/minecraft/worldgen/noise/".length(),path.length()-5);
     for(long seed:new long[]{0,2641,-2641}){
       var root=new XoroshiroRandomSource(seed).forkPositional();
       var noise=profile.create(root.fromHashOf("minecraft:"+name));
       for(int i=0;i<128;i++){
          double x=(i%32-16)*33.125,y=((i*17)%128-64)*1.125,z=((i*127)%97-48)*21.125;
          if(i%16==0)x+=33554432.0;
          System.out.printf(java.util.Locale.ROOT,"%s\t%d\t%.17g\t%.17g\t%.17g\t%08x%n",name,seed,x,y,z,Float.floatToIntBits(noise.get(x,y,z)));
       }
     }
    }
   }
 }
}
