import java.io.*;
import java.lang.reflect.*;
import java.nio.file.*;
import java.util.*;
import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.gamerules.GameRules;
import net.minecraft.world.level.storage.LevelStorageSource;
import net.minecraft.server.packs.repository.ServerPacksSource;
import net.minecraft.gametest.framework.GameTestServer;
public class WeatherOracle{
 static Field field(String n)throws Exception{var f=Level.class.getDeclaredField(n);f.setAccessible(true);return f;}
 public static void main(String[] args)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
  var acc=LevelStorageSource.createDefault(Path.of(args[1])).createAccess("weather-qa");
  var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);
  var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);
  var level=srv.overworld();if(!level.canHaveWeather())throw new IllegalStateException("QA dimension lacks weather");
  var tick=ServerLevel.class.getDeclaredMethod("advanceWeatherCycle");tick.setAccessible(true);
  var rain=field("rainLevel");var oldRain=field("oRainLevel");var thunder=field("thunderLevel");var oldThunder=field("oThunderLevel");
  var state=level.getWeatherData();var rng=level.getRandom();
  try(var out=new PrintWriter(args[0])){
    out.println("R\t"+rng.getClass().getName());
    int i=0;
    for(boolean advance:new boolean[]{true,false})for(boolean raining:new boolean[]{true,false})for(boolean thundering:new boolean[]{true,false})
      for(int[] timer:new int[][]{{0,0,0},{0,1,2},{0,2,1},{1,23,5},{3,0,0},{0,1000,1000}})for(float start:new float[]{0f,.35f,1f}){
       long seed=2641L+i*19;rng.setSeed(seed);
       state.setClearWeatherTime(timer[0]);state.setRainTime(timer[1]);state.setThunderTime(timer[2]);
       state.setRaining(raining);state.setThundering(thundering);
       level.setRainLevel(start);level.setThunderLevel(start*.7f);
       level.getGameRules().set(GameRules.ADVANCE_WEATHER,advance,srv);
       out.printf(Locale.ROOT,"C\t%d\t%d\t%b\t%b\t%b\t%d\t%d\t%d\t%s\t%s%n",i,seed,advance,raining,thundering,timer[0],timer[1],timer[2],Float.toString(rain.getFloat(level)),Float.toString(thunder.getFloat(level)));
       for(int t=1;t<=128;t++){
         tick.invoke(level);
         out.printf(Locale.ROOT,"T\t%d\t%d\t%d\t%d\t%d\t%b\t%b\t%s\t%s\t%s\t%s\t%s\t%s%n",i,t,state.getClearWeatherTime(),state.getRainTime(),state.getThunderTime(),state.isRaining(),state.isThundering(),Float.toString(oldRain.getFloat(level)),Float.toString(rain.getFloat(level)),Float.toString(oldThunder.getFloat(level)),Float.toString(thunder.getFloat(level)),Float.toString(level.getRainLevel(.37f)),Float.toString(level.getThunderLevel(.37f)));
       }
       out.printf("E\t%d\t%d%n",i,rng.nextLong());i++;
      }
  }
  System.exit(0);
 }
}
