import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.entity.projectile.throwableitemprojectile.Snowball;import net.minecraft.world.item.*;import java.util.*;import java.io.*;import java.nio.file.*;
public class SnowballRenderOracle{
 public static void main(String[]a)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("snowball-render");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);
 var s=new Snowball(w,8.5,110,8.5,new ItemStack(Items.SNOWBALL));var q=s.getLightProbePosition(1f);
 try(var out=new PrintWriter(a[0])){out.printf(Locale.ROOT,"dimensions\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g%n",(double)s.getBbWidth(),(double)s.getBbHeight(),(double)s.getEyeHeight(),q.x-8.5,q.y-110,q.z-8.5);
 for(int age=0;age<=3;age++)for(double d:new double[]{0,1,12.249999,12.25,100,4095.99,4096,5000}){s.tickCount=age;out.printf(Locale.ROOT,"cull\t%d\t%.17g\t%b%n",age,d,s.shouldRenderAtSqrDistance(d));}
 }System.exit(0);}
}
