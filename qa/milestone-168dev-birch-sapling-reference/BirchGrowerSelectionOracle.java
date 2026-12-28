import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.world.level.block.grower.TreeGrower;
import net.minecraft.world.level.levelgen.LegacyRandomSource;
import net.minecraft.util.RandomSource;
import net.minecraft.resources.ResourceKey;
import java.io.PrintWriter;
public class BirchGrowerSelectionOracle {
 public static void main(String[] args)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
  var method=TreeGrower.class.getDeclaredMethod("getConfiguredFeature",RandomSource.class,boolean.class);method.setAccessible(true);
  try(var out=new PrintWriter(args[0])){
   for(int seed=-1024;seed<1024;seed++)for(boolean flowers:new boolean[]{false,true}){
    var r=new LegacyRandomSource(seed);var k=(ResourceKey<?>)method.invoke(TreeGrower.BIRCH,r,flowers);
    out.printf("S\t%d\t%b\t%s\t%d%n",seed,flowers,k.identifier(),r.nextLong());
   }
  }
  System.exit(0);
 }
}
