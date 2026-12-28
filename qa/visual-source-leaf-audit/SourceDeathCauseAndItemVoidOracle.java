import java.io.*;import java.util.*;import java.nio.file.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.*;import net.minecraft.world.entity.player.Player;import net.minecraft.world.damagesource.*;import net.minecraft.world.entity.item.ItemEntity;import net.minecraft.world.item.*;import net.minecraft.world.phys.Vec3;import net.minecraft.network.chat.Component;import net.minecraft.network.chat.contents.TranslatableContents;import com.mojang.authlib.GameProfile;
public class SourceDeathCauseAndItemVoidOracle {
 static int id=0;
 static class Probe extends Player{
  Component captured;
  Probe(ServerLevel w,String name){super(w,new GameProfile(UUID.nameUUIDFromBytes(("death-cause-"+id++).getBytes(java.nio.charset.StandardCharsets.UTF_8)),name));GameType.SURVIVAL.updatePlayerAbilities(getAbilities());}
  public GameType gameMode(){return GameType.SURVIVAL;}
  @Override public void die(DamageSource source){captured=getCombatTracker().getDeathMessage();super.die(source);}
 }
 static void death(PrintWriter out, ServerLevel w,String label,DamageSource cause,double fall,boolean assist)throws Exception {
  var p=new Probe(w,"NativeQA");p.setPos(8.5,110,8.5);p.setHealth(20);
  if(assist){var attacker=new Probe(w,"AssistQA");attacker.setPos(9.5,110,8.5);p.hurtServer(w,w.damageSources().playerAttack(attacker),1f);}
  p.setHealth(1);p.fallDistance=fall;boolean accepted=p.hurtServer(w,cause,6f);if(p.captured==null||!accepted||!p.isDeadOrDying())throw new IllegalStateException("Not lethal "+label);
  var cc=p.captured.getContents();if(!(cc instanceof TranslatableContents t))throw new IllegalStateException("unexpected "+cc);
  var args=new ArrayList<String>();for(Object o:t.getArgs())args.add(o instanceof Component c?c.getString():String.valueOf(o));
  out.printf(Locale.ROOT,"D\t%s\t%s\t%.12f\t%b\t%b\t%.9g\t%s\t%d\t%s\t%s%n",label,cause.getMsgId(),fall,assist,accepted,p.getHealth(),t.getKey(),args.size(),String.join("|",args),p.captured.getString());
 }
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-death-cause-item-void");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();double edge=w.getMinY()-64.0;
  try(var out=new PrintWriter(a[0])){
   for(double f:new double[]{0,4.99,5,5.01,10,35})death(out,w,"fall",w.damageSources().fall(),f,false);
   death(out,w,"generic",w.damageSources().generic(),0,false);death(out,w,"drown",w.damageSources().drown(),0,false);death(out,w,"freeze",w.damageSources().freeze(),0,false);death(out,w,"starve",w.damageSources().starve(),0,false);death(out,w,"void",w.damageSources().fellOutOfWorld(),35,false);
   for(double f:new double[]{5.0,5.01,35})death(out,w,"fall_assist",w.damageSources().fall(),f,true);
   for(double y:new double[]{edge+.01,edge,edge-.01,edge-1})for(double v:new double[]{-.3,.3,0})for(int phase=0;phase<4;phase++){
    var item=new ItemEntity(w,8.5,y,8.5,new ItemStack(Items.DIRT,3));item.setId(10000+phase);item.setDeltaMovement(new Vec3(0,v,0));item.setPickUpDelay(40);
    for(int t=1;t<=6;t++){double preY=item.getY(),preVy=item.getDeltaMovement().y;w.tickNonPassenger(item);out.printf(Locale.ROOT,"T\t%.12f\t%.12f\t%d\t%d\t%.12f\t%.12f\t%.12f\t%.12f\t%b\t%s\t%d\t%d%n",y,v,phase,t,preY,preVy,item.getY(),item.getDeltaMovement().y,item.isRemoved(),item.getRemovalReason(),item.tickCount,item.getItem().getCount());if(item.isRemoved())break;}
   }
  }
  System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}