import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.item.*;import net.minecraft.world.entity.item.ItemEntity;import com.mojang.authlib.GameProfile;import java.nio.file.*;import java.util.*;import java.io.*;
public class ThrowOracle{
 public static void main(String[]a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var access=LevelStorageSource.createDefault(Path.of(a[0])).createAccess("throw-fixture");var server=GameTestServer.create(Thread.currentThread(),access,ServerPacksSource.createPackRepository(access),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(server);var w=server.overworld();w.getChunk(0,0);
 var p=new ServerPlayer(server,w,new GameProfile(UUID.fromString("00000000-0000-0000-0000-000000000001"),"Fixture"),ClientInformation.createDefault());p.setPos(8.5,101,8.5);
 var delay=ItemEntity.class.getDeclaredField("pickupDelay");delay.setAccessible(true);
 try(var o=new PrintWriter(a[1])){for(int k=0;k<128;k++){float yaw=(k*27.31f)%360f,pitch=(k*11.13f)%170f-85f;long seed=2641L+k;
 p.setYRot(yaw+180f);p.setXRot(-pitch);p.getRandom().setSeed(seed);
 var e=p.createItemStackToDrop(new ItemStack(Items.RAW_COPPER,1),false,true);var v=e.getDeltaMovement();
 o.printf("%d\t%.9g\t%.9g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%d%n",seed,yaw,pitch,e.getX(),e.getY(),e.getZ(),v.x,v.y,v.z,delay.getInt(e));}
 }System.exit(0);}catch(Throwable t){t.printStackTrace();System.exit(1);}}
}
