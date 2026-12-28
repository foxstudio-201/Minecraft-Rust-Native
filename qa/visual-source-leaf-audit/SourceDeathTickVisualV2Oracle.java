import java.io.*;import java.util.*;import java.nio.file.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.*;import net.minecraft.world.entity.player.Player;import net.minecraft.world.damagesource.DamageSource;import net.minecraft.world.phys.Vec3;import net.minecraft.world.level.block.Blocks;import net.minecraft.core.BlockPos;import com.mojang.authlib.GameProfile;
public class SourceDeathTickVisualV2Oracle {
 static int id=0;
 static class Probe extends Player{
  int accepted;String cause="";int deathOnHurt,hurtOnHurt,durationOnHurt;float dirOnHurt;
  Probe(ServerLevel w){super(w,new GameProfile(UUID.nameUUIDFromBytes(("source-death-tick-visual-"+id++).getBytes(java.nio.charset.StandardCharsets.UTF_8)),"NativeQA"));GameType.SURVIVAL.updatePlayerAbilities(getAbilities());}
  public GameType gameMode(){return GameType.SURVIVAL;}
  @Override public boolean hurtServer(ServerLevel w,DamageSource source,float f){boolean a=super.hurtServer(w,source,f);if(a){accepted++;cause=source.getMsgId();deathOnHurt=deathTime;hurtOnHurt=hurtTime;durationOnHurt=hurtDuration;dirOnHurt=getHurtDir();}return a;}
 }
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var access=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-death-tick-visual-v2");var srv=GameTestServer.create(Thread.currentThread(),access,ServerPacksSource.createPackRepository(access),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);
  for(int x=6;x<=10;x++)for(int z=6;z<=10;z++){w.setBlock(new BlockPos(x,110,z),Blocks.STONE.defaultBlockState(),2);for(int y=111;y<=145;y++)w.setBlock(new BlockPos(x,y,z),Blocks.AIR.defaultBlockState(),2);}
  try(var out=new PrintWriter(a[0])){
   for(String label:new String[]{"fall","void"})for(float yaw:new float[]{0,27,-107}){
    var p=new Probe(w);p.setPos(8.5,label.equals("fall")?142:w.getMinY()-65,8.5);p.setYRot(yaw);p.setHealth(1);p.setDeltaMovement(Vec3.ZERO);
    for(int t=1;t<=100;t++){int old=p.accepted;double preY=p.getY();Vec3 pre=p.position();w.tickNonPassenger(p);if(label.equals("fall")&&!p.isDeadOrDying())p.updateFallDistanceAndCheckFallDamageForClientControlledEntity(p.position().subtract(pre),p.onGround());out.printf(Locale.ROOT,"T\t%s\t%.9g\t%d\t%.12f\t%.12f\t%.9g\t%b\t%s\t%d\t%d\t%d\t%.9g\t%d\t%d\t%d\t%.9g\t%b%n",label,yaw,t,preY,p.getY(),p.getHealth(),p.accepted>old,p.cause,p.deathOnHurt,p.hurtOnHurt,p.durationOnHurt,p.dirOnHurt,p.deathTime,p.hurtTime,p.hurtDuration,p.getHurtDir(),p.isRemoved());if(p.isRemoved())break;}
   }
  }System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}