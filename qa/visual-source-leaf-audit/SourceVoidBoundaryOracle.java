import java.io.*;import java.util.*;import java.nio.file.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.*;import net.minecraft.world.entity.player.Player;import net.minecraft.world.damagesource.DamageSource;import net.minecraft.world.phys.Vec3;import net.minecraft.util.ProblemReporter;import com.mojang.authlib.GameProfile;
public class SourceVoidBoundaryOracle {
 static int id=0;
 static class Probe extends Player{
  final GameType mode; int calls; boolean accepted; double damageY; String damage="";
  Probe(ServerLevel w,GameType m){super(w,new GameProfile(UUID.nameUUIDFromBytes(("void-boundary-"+id++).getBytes(java.nio.charset.StandardCharsets.UTF_8)),"Fixture"));mode=m;m.updatePlayerAbilities(getAbilities());}
  public GameType gameMode(){return mode;}
  @Override public boolean hurtServer(ServerLevel w,DamageSource s,float f){calls++;damageY=getY();damage=s.typeHolder().getRegisteredName();accepted=super.hurtServer(w,s,f);return accepted;}
 }
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-void-boundary");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();double edge=w.getMinY()-64.0;
  try(var out=new PrintWriter(a[0])){
   for(var mode:new GameType[]{GameType.SURVIVAL,GameType.CREATIVE,GameType.SPECTATOR})for(double y:new double[]{edge+.01,edge,edge-.01})for(double v:new double[]{-.3,.3,0}){
    var p=new Probe(w,mode);p.setPos(8.5,y,8.5);p.setDeltaMovement(new Vec3(0,v,0));p.setHealth(20);
    for(int t=1;t<=6;t++){double preY=p.getY(),preVy=p.getDeltaMovement().y,preHP=p.getHealth();p.calls=0;p.accepted=false;p.damageY=Double.NaN;p.damage="";w.tickNonPassenger(p);out.printf(Locale.ROOT,"T\t%s\t%.12f\t%.12f\t%d\t%.12f\t%.12f\t%.9g\t%.12f\t%.12f\t%.9g\t%d\t%b\t%.12f\t%s\t%d\t%d%n",mode,y,v,t,preY,preVy,preHP,p.getY(),p.getDeltaMovement().y,p.getHealth(),p.calls,p.accepted,p.damageY,p.damage,p.hurtTime,p.damageCooldownTime);}
   }
   for(double y:new double[]{edge+.01,edge,edge-.01,-1000,-20000000,-20000001,20000001}){
    var p=new Probe(w,GameType.SURVIVAL);p.setPos(8.5,y,8.5);p.setDeltaMovement(new Vec3(0,-.3,0));p.setHealth(20);
    var value=TagValueOutput.createWithContext(ProblemReporter.DISCARDING,w.registryAccess());p.saveWithoutId(value);var tag=value.buildResult();var next=new Probe(w,GameType.SURVIVAL);next.load(TagValueInput.create(ProblemReporter.DISCARDING,w.registryAccess(),tag));out.printf(Locale.ROOT,"S\t%.12f\t%.12f\t%.12f\t%.9g\t%d\t%s%n",y,next.getY(),next.getDeltaMovement().y,next.getHealth(),next.tickCount,tag.toString());
   }
  }
  System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}