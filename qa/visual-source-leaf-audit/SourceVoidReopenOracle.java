import java.io.*;import java.util.*;import java.nio.file.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.*;import net.minecraft.world.entity.player.Player;import net.minecraft.world.damagesource.DamageSource;import net.minecraft.world.item.*;import net.minecraft.world.phys.Vec3;import net.minecraft.util.ProblemReporter;import com.mojang.authlib.GameProfile;
public class SourceVoidReopenOracle{
 static int id=0;
 static class Probe extends Player{
  final GameType mode;int calls;boolean accepted;float amount;
  Probe(ServerLevel w,GameType m){super(w,new GameProfile(UUID.nameUUIDFromBytes(("void-reopen-"+id++).getBytes(java.nio.charset.StandardCharsets.UTF_8)),"Fixture"));mode=m;m.updatePlayerAbilities(getAbilities());}
  public GameType gameMode(){return mode;}
  @Override public boolean hurtServer(ServerLevel w,DamageSource s,float f){calls++;amount=f;accepted=super.hurtServer(w,s,f);return accepted;}
  float sourceLastHurt(){return lastHurt;}
 }
 static String vec(Vec3 v){return String.format(Locale.ROOT,"%.12f\t%.12f\t%.12f",v.x,v.y,v.z);}
 static void row(PrintWriter out,String c,String phase,int t,Probe p){out.printf(Locale.ROOT,"T\t%s\t%s\t%d\t%d\t%s\t%s\t%.9g\t%d\t%d\t%.9g\t%d\t%b\t%b\t%d%n",c,phase,t,p.tickCount,vec(p.position()),vec(p.getDeltaMovement()),p.getHealth(),p.hurtTime,p.damageCooldownTime,p.sourceLastHurt(),p.calls,p.accepted,p.isDeadOrDying(),p.getInventory().getItem(0).getCount());}
 static Probe initial(ServerLevel w){var p=new Probe(w,GameType.SURVIVAL);p.setPos(8.5,w.getMinY()-65,8.5);p.setHealth(20);p.getInventory().setItem(0,new ItemStack(Items.DIRT,3));return p;}
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-void-reopen");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();
  try(var out=new PrintWriter(a[0])){
   for(int at:new int[]{0,5,10}){
    String c="reopen_"+at;var p=initial(w);row(out,c,"initial",0,p);
    for(int t=1;t<=35;t++){p.accepted=false;w.tickNonPassenger(p);row(out,c,"tick",t,p);
      if(at==t){var value=TagValueOutput.createWithContext(ProblemReporter.DISCARDING,w.registryAccess());p.saveWithoutId(value);var tag=value.buildResult();out.printf("S\t%s\t%d\t%s%n",c,t,tag.toString());var next=new Probe(w,GameType.SURVIVAL);next.load(TagValueInput.create(ProblemReporter.DISCARDING,w.registryAccess(),tag));p=next;row(out,c,"loaded",t,p);}
    }
   }
   for(int back:new int[]{6,10,11,15}){
    String c="reentry_"+back;var p=initial(w);row(out,c,"initial",0,p);
    for(int t=1;t<=25;t++){if(t>=2&&t<back){p.setPos(8.5,w.getMinY()-63.9,8.5);p.setDeltaMovement(Vec3.ZERO);}if(t==back){p.setPos(8.5,w.getMinY()-65,8.5);p.setDeltaMovement(Vec3.ZERO);}p.accepted=false;w.tickNonPassenger(p);row(out,c,"tick",t,p);}
   }
  }
  System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}