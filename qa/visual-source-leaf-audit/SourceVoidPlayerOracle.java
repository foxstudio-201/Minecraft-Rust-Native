import java.io.*;import java.util.*;import java.nio.file.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.*;import net.minecraft.world.entity.player.Player;import net.minecraft.world.damagesource.DamageSource;import net.minecraft.world.item.*;import com.mojang.authlib.GameProfile;
public class SourceVoidPlayerOracle {
 static int invuln(Probe p)throws Exception{var f=net.minecraft.world.entity.Entity.class.getDeclaredField("invulnerableTime");f.setAccessible(true);return f.getInt(p);} static class Probe extends Player{
  final GameType mode;int calls;float amount;String damage="";
  Probe(ServerLevel w,GameType m,int id){super(w,new GameProfile(UUID.nameUUIDFromBytes(("void-"+id).getBytes(java.nio.charset.StandardCharsets.UTF_8)),"VoidFixture"));mode=m;m.updatePlayerAbilities(getAbilities());}
  public GameType gameMode(){return mode;}
  @Override public boolean hurtServer(ServerLevel w,DamageSource s,float f){calls++;amount=f;damage=s.typeHolder().getRegisteredName();return super.hurtServer(w,s,f);}
 }
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-void-player");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();int min=w.getMinY(),id=0;
  try(var out=new PrintWriter(a[0])){
   for(GameType mode:new GameType[]{GameType.SURVIVAL,GameType.CREATIVE,GameType.SPECTATOR}){
    for(double y:new double[]{min-5,min-63.999,min-64,min-64.000001,min-65,min-100}){var p=new Probe(w,mode,id++);p.setPos(8.5,y,8.5);p.setHealth(20);p.checkBelowWorld();out.printf(Locale.ROOT,"V\t%s\t%d\t%.8f\t%d\t%s\t%.9g\t%.9g\t%d\t%b%n",mode,min,y,p.calls,p.damage,p.amount,p.getHealth(),invuln(p),p.isRemoved());}
    var p=new Probe(w,mode,id++);p.setPos(8.5,min-65,8.5);p.setHealth(20);p.getInventory().setItem(0,new ItemStack(Items.DIRT,3));
    for(int t=0;t<=60;t++){
     if(t>0&&!p.isRemoved())w.tickNonPassenger(p);
     out.printf(Locale.ROOT,"T\t%s\t%d\t%.12f\t%.9g\t%d\t%d\t%s\t%.9g\t%b\t%b\t%d%n",mode,t,p.getY(),p.getHealth(),invuln(p),p.calls,p.damage,p.amount,p.isRemoved(),p.isDeadOrDying(),p.getInventory().getItem(0).getCount());
    }
   }
  }
  System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}