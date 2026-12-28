import java.io.*;
import java.util.*;
import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.level.levelgen.Heightmap;
public class WeatherHeightOracle{
 public static void main(String[]args)throws Exception{
   SharedConstants.tryDetectVersion();Bootstrap.bootStrap(); var acc=net.minecraft.world.level.storage.LevelStorageSource.createDefault(java.nio.file.Path.of(args[1])).createAccess("weather-height-qa"); var srv=net.minecraft.gametest.framework.GameTestServer.create(Thread.currentThread(),acc,net.minecraft.server.packs.repository.ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=net.minecraft.gametest.framework.GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv); if(!Heightmap.Types.MOTION_BLOCKING.isOpaque().test(net.minecraft.world.level.block.Blocks.STONE.defaultBlockState())) throw new IllegalStateException("Source registry tags not bound");
   var names=new TreeSet<>(Arrays.asList(RuntimeLightProfilesOracle.NAMES));
   var sorted=new TreeMap<String,Boolean>();
   for(var b:BuiltInRegistries.BLOCK)if(names.contains(BuiltInRegistries.BLOCK.getKey(b).getPath())){
     for(var state:b.getStateDefinition().getPossibleStates())sorted.put(RuntimeLightProfilesOracle.name(state),Heightmap.Types.MOTION_BLOCKING.isOpaque().test(state));
   }
   try(var out=new PrintWriter(args[0])){for(var entry:sorted.entrySet())out.printf("%s\t%b%n",entry.getKey(),entry.getValue());} System.exit(0);
 }
}

