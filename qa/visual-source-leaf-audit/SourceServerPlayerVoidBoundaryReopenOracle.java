import java.io.*;import net.minecraft.util.ProblemReporter;import java.util.*;import java.nio.file.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.server.level.*;import net.minecraft.server.network.*;import net.minecraft.network.protocol.Packet;import io.netty.channel.ChannelFutureListener;import net.minecraft.world.level.*;import net.minecraft.world.level.storage.*;import net.minecraft.world.level.gamerules.GameRules;import net.minecraft.world.entity.*;import net.minecraft.world.entity.item.ItemEntity;import net.minecraft.world.damagesource.DamageSource;import net.minecraft.world.item.*;import net.minecraft.world.phys.Vec3;import com.mojang.authlib.GameProfile;import sun.misc.Unsafe;
public class SourceServerPlayerVoidBoundaryReopenOracle {
 static class Sink extends ServerGamePacketListenerImpl{
  Sink(){super(null,null,null,null);}
  @Override public void send(Packet<?> p){}
  @Override public void send(Packet<?> p,ChannelFutureListener f){}
  @Override public void markClientUnloadedAfterDeath(){}
  @Override public void tickClientLoadTimeout(){}
 }
 static int id=0;
 static class Probe extends ServerPlayer{
  int calls,accepted,deathEvents,createdDrops;double damageY;String damage="";
  Probe(GameTestServer srv,ServerLevel w){super(srv,w,new GameProfile(UUID.nameUUIDFromBytes(("server-full-void-"+id++).getBytes(java.nio.charset.StandardCharsets.UTF_8)),"NativeQA"),ClientInformation.createDefault());}
  @Override public boolean hurtServer(ServerLevel w,DamageSource s,float f){calls++;damageY=getY();damage=s.getMsgId();boolean a=super.hurtServer(w,s,f);if(a)accepted++;return a;}
  @Override public void die(DamageSource s){deathEvents++;super.die(s);}
  @Override public ItemEntity createItemStackToDrop(ItemStack stack,boolean scatter,boolean thrower){var e=super.createItemStackToDrop(stack,scatter,thrower);if(e!=null)createdDrops++;return e;}
 }
 static String vec(Vec3 v){return String.format(Locale.ROOT,"%.12f\t%.12f\t%.12f",v.x,v.y,v.z);}
 static void row(PrintWriter o,String label,int t,Probe p){o.printf(Locale.ROOT,"T\t%s\t%d\t%s\t%s\t%.9g\t%d\t%.9g\t%d\t%d\t%d\t%.9g\t%d\t%d\t%d\t%.12f\t%s\t%d\t%d\t%d\t%d\t%b\t%s\t%.9g%n",label,t,vec(p.position()),vec(p.getDeltaMovement()),p.getHealth(),p.getFoodData().getFoodLevel(),p.getFoodData().getSaturationLevel(),p.deathTime,p.hurtTime,p.hurtDuration,p.getHurtDir(),p.damageCooldownTime,p.calls,p.accepted,p.damageY,p.damage,p.deathEvents,p.createdDrops,p.getInventory().getItem(0).getCount(),p.getInventory().getSelectedSlot(),p.isRemoved(),p.getRemovalReason(),p.getEyeHeight());}
 static Probe setup(Unsafe u,GameTestServer srv,ServerLevel w,java.lang.reflect.Method setmode,double y,double vy)throws Exception{
  var p=new Probe(srv,w);p.connection=(Sink)u.allocateInstance(Sink.class);setmode.invoke(p.gameMode,GameType.SURVIVAL,GameType.SURVIVAL);p.setPos(8.5,y,8.5);p.setHealth(20);p.setDeltaMovement(new Vec3(0,vy,0));p.getInventory().setItem(0,new ItemStack(Items.DIRT,3));p.getInventory().setSelectedSlot(2);return p;
 }
 static void step(Probe p){p.tickCount++;p.tick();p.doTick();}
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(Unsafe)uf.get(null);var setmode=ServerPlayerGameMode.class.getDeclaredMethod("setGameModeForPlayer",GameType.class,GameType.class);setmode.setAccessible(true);
  var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-server-void-boundary-reopen");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getGameRules().set(GameRules.SHOW_DEATH_MESSAGES,false,srv);w.getGameRules().set(GameRules.FORGIVE_DEAD_PLAYERS,false,srv);w.getGameRules().set(GameRules.KEEP_INVENTORY,true,srv);double edge=w.getMinY()-64;
  try(var out=new PrintWriter(a[0])){
   w.getGameRules().set(GameRules.NATURAL_HEALTH_REGENERATION,false,srv);
   for(double y:new double[]{edge+.01,edge,edge-.01})for(double vy:new double[]{-.3,0,.3}){
    var p=setup(u,srv,w,setmode,y,vy);String c="boundary_"+y+"_"+vy;row(out,c,0,p);
    for(int t=1;t<=6;t++){step(p);row(out,c,t,p);}
   }
   for(boolean regen:new boolean[]{false,true}){
    w.getGameRules().set(GameRules.NATURAL_HEALTH_REGENERATION,regen,srv);
    for(int at:new int[]{0,5,10}){
     var p=setup(u,srv,w,setmode,edge-1,0);String c="reopen_"+regen+"_"+at;row(out,c,0,p);
     for(int t=1;t<=30;t++){step(p);row(out,c,t,p);if(t==at){var value=TagValueOutput.createWithContext(ProblemReporter.DISCARDING,w.registryAccess());p.saveWithoutId(value);var tag=value.buildResult();out.printf("N\t%s\t%d\t%s%n",c,t,tag.toString());var next=setup(u,srv,w,setmode,edge-1,0);next.load(TagValueInput.create(ProblemReporter.DISCARDING,w.registryAccess(),tag));p=next;row(out,c+"_loaded",t,p);}}
    }
    for(int back:new int[]{6,10,11,15}){var p=setup(u,srv,w,setmode,edge-1,0);String c="reentry_"+regen+"_"+back;row(out,c,0,p);
     for(int t=1;t<=25;t++){if(t>=2&&t<back){p.setPos(8.5,edge+.1,8.5);p.setDeltaMovement(Vec3.ZERO);}if(t==back){p.setPos(8.5,edge-1,8.5);p.setDeltaMovement(Vec3.ZERO);}step(p);row(out,c,t,p);}
    }
   }
  }System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}