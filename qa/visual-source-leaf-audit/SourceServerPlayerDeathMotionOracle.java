import java.io.*;import java.util.*;import java.nio.file.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.server.network.*;import net.minecraft.network.protocol.Packet;import io.netty.channel.ChannelFutureListener;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.gamerules.GameRules;import net.minecraft.world.entity.*;import net.minecraft.world.phys.*;import net.minecraft.core.*;import com.mojang.authlib.GameProfile;import sun.misc.Unsafe;
public class SourceServerPlayerDeathMotionOracle {
 static class Sink extends ServerGamePacketListenerImpl{
  Sink(){super(null,null,null,null);}
  @Override public void send(Packet<?> p){}
  @Override public void send(Packet<?> p,ChannelFutureListener f){}
  @Override public void markClientUnloadedAfterDeath(){}
 }
 static int id=0;
 static String vec(Vec3 v){return String.format(Locale.ROOT,"%.12f\t%.12f\t%.12f",v.x,v.y,v.z);}
 static void row(PrintWriter o,float yaw,String phase,int t,ServerPlayer p){var pose=p.getPose();var dim=p.getDimensions(pose);o.printf(Locale.ROOT,"T\t%.9g\t%s\t%d\t%s\t%s\t%.9g\t%d\t%d\t%d\t%.9g\t%s\t%.9g\t%.9g\t%.9g\t%b\t%b%n",yaw,phase,t,vec(p.position()),vec(p.getDeltaMovement()),p.getHealth(),p.deathTime,p.hurtTime,p.hurtDuration,p.getHurtDir(),pose,dim.width(),dim.height(),p.getEyeHeight(),p.onGround(),p.isRemoved());}
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(Unsafe)uf.get(null);var setmode=ServerPlayerGameMode.class.getDeclaredMethod("setGameModeForPlayer",GameType.class,GameType.class);setmode.setAccessible(true);
  var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-server-player-death-motion");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getGameRules().set(GameRules.SHOW_DEATH_MESSAGES,false,srv);w.getGameRules().set(GameRules.FORGIVE_DEAD_PLAYERS,false,srv);w.getGameRules().set(GameRules.KEEP_INVENTORY,true,srv);
  for(int x=6;x<=10;x++)for(int z=6;z<=10;z++){w.setBlock(new BlockPos(x,110,z),Blocks.STONE.defaultBlockState(),2);for(int y=111;y<=145;y++)w.setBlock(new BlockPos(x,y,z),Blocks.AIR.defaultBlockState(),2);}
  try(var out=new PrintWriter(a[0])){
   for(float yaw:new float[]{0,27,-107}){
    var p=new ServerPlayer(srv,w,new GameProfile(UUID.nameUUIDFromBytes(("death-motion-"+id++).getBytes(java.nio.charset.StandardCharsets.UTF_8)),"NativeQA"),ClientInformation.createDefault());p.connection=(Sink)u.allocateInstance(Sink.class);setmode.invoke(p.gameMode,GameType.SURVIVAL,GameType.SURVIVAL);
    p.setPos(8.5,111.703366231184,8.5);p.setYRot(yaw);p.setHealth(1);p.setDeltaMovement(new Vec3(0,-1.7,0));p.fallDistance=30.296633768816;row(out,yaw,"before",0,p);
    var pre=p.position();p.move(MoverType.SELF,new Vec3(0,-1.7,0));var move=p.position().subtract(pre);p.setOnGroundWithMovement(p.onGround(),move);p.updateFallDistanceAndCheckFallDamageForClientControlledEntity(move,p.onGround());row(out,yaw,"landed",0,p);
    if(p.getHealth()!=0||p.deathTime!=0)throw new IllegalStateException("actual source ServerPlayer not lethally landed: "+p.getY()+" "+p.getHealth()+" "+p.fallDistance);
    for(int t=1;t<=20;t++){p.tickCount++;p.doTick();row(out,yaw,"post",t,p);if(p.isRemoved())break;}
   }
  }System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}