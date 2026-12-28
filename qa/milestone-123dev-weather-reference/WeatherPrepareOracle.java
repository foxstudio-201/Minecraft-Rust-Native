import java.io.*;
import java.lang.reflect.*;
import java.nio.file.*;
import java.util.*;
import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.saveddata.WeatherData;
import net.minecraft.world.level.storage.LevelStorageSource;
import net.minecraft.server.packs.repository.ServerPacksSource;
import net.minecraft.gametest.framework.GameTestServer;
public class WeatherPrepareOracle{
 public static void main(String[]args)throws Exception{
   SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
   var acc=LevelStorageSource.createDefault(Path.of(args[1])).createAccess("weather-prepare-qa");
   var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);
   var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);
   var level=srv.overworld();var method=ServerLevel.class.getDeclaredMethod("prepareWeather",WeatherData.class);method.setAccessible(true);
   var fields=new ArrayList<Field>();for(String n:new String[]{"oRainLevel","rainLevel","oThunderLevel","thunderLevel"}){var f=Level.class.getDeclaredField(n);f.setAccessible(true);fields.add(f);}
   try(var out=new PrintWriter(args[0])){
      for(boolean rain:new boolean[]{false,true})for(boolean thunder:new boolean[]{false,true}){
        // Fresh Level initializes old/current interpolation fields to 0. The original
        // WeatherData contains integer timers+flags, not interpolated float strengths.
        for(var f:fields)f.setFloat(level,0f);
        var data=new WeatherData(123,456,789,rain,thunder);
        method.invoke(level,data);
        out.printf(Locale.ROOT,"%b\t%b\t%d\t%d\t%d",rain,thunder,data.getClearWeatherTime(),data.getRainTime(),data.getThunderTime());
        for(var field:fields)out.printf("\t%s",Float.toString(field.getFloat(level)));
        out.println();
      }
   }
   System.exit(0);
 }
}
