import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.entity.projectile.throwableitemprojectile.Snowball;import net.minecraft.world.entity.Entity;import net.minecraft.world.item.*;import net.minecraft.world.phys.Vec3;import net.minecraft.util.RandomSource;import com.mojang.authlib.GameProfile;import java.util.*;import java.io.*;import java.nio.file.*;
public class SnowballLaunchOracle{
 public static void main(String[]a)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("snowball-launch");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);
 var p=new ServerPlayer(srv,w,new GameProfile(UUID.fromString("00000000-0000-0000-0000-000000000001"),"Fixture"),ClientInformation.createDefault());p.setPos(0.5,101,0.5);var randomField=Entity.class.getDeclaredField("random");randomField.setAccessible(true);
 try(var out=new PrintWriter(a[0])){
 for(float yaw:new float[]{0,45,90,-120,180})for(float pitch:new float[]{0,20,-45})for(boolean ground:new boolean[]{true,false})for(int seed:new int[]{2641,0,-1}){
 p.setYRot(yaw);p.setXRot(pitch);p.setOnGround(ground);p.setDeltaMovement(new Vec3(.1,.2,-.3));p.setKnownMovement(new Vec3(.1,.2,-.3));var s=new Snowball(w,p,new ItemStack(Items.SNOWBALL));
 var r=(RandomSource)randomField.get(s);r.setSeed(seed);var before=s.position();s.shootFromRotation(p,pitch,yaw,0f,1.5f,1f);var v=s.getDeltaMovement();
 out.printf(Locale.ROOT,"%.9g\t%.9g\t%b\t%d\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g%n",yaw,pitch,ground,seed,before.x,before.y,before.z,v.x,v.y,v.z);
 }
 }System.exit(0);}
}

