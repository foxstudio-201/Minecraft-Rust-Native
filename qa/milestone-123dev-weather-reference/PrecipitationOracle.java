import java.io.*;
import java.lang.reflect.*;
import java.util.*;
import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.data.registries.VanillaRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.core.BlockPos;
import net.minecraft.world.level.biome.Biome;
public class PrecipitationOracle{
 public static void main(String[]args)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
  var lookup=VanillaRegistries.createWorldLookup().lookupOrThrow(Registries.BIOME);
  var method=Biome.class.getDeclaredMethod("getHeightAdjustedTemperature",BlockPos.class,int.class);method.setAccessible(true);
  try(var out=new PrintWriter(args[0])){
   for(var holder:lookup.listElements().toList()){
      String name=holder.key().identifier().getPath();var biome=holder.value();
      for(int i=0;i<96;i++){
        int x=(i*98761)%20001-10000,z=(i*37919)%13001-6500;
        int y=switch(i%8){case 0->-64;case 1->0;case 2->63;case 3->80;case 4->81;case 5->120;case 6->200;default->319;};
        var p=new BlockPos(x,y,z);float temp=(Float)method.invoke(biome,p,63);
        out.printf(Locale.ROOT,"%s\t%d\t%d\t%d\t%s\t%s%n",name,x,y,z,Float.toString(temp),biome.getPrecipitationAt(p,63).name());
      }
   }
  }
 }
}
