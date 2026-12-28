import java.io.*;import java.util.*;import java.nio.file.*;import java.lang.reflect.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.*;import net.minecraft.world.entity.player.Player;import net.minecraft.util.ProblemReporter;import net.minecraft.world.phys.Vec3;import net.minecraft.world.level.block.Blocks;import net.minecraft.core.BlockPos;
import net.minecraft.client.renderer.GameRenderer;import net.minecraft.client.renderer.state.GameRenderState;import net.minecraft.client.renderer.state.level.CameraRenderState;import net.minecraft.client.renderer.state.level.CameraEntityRenderState;import com.mojang.blaze3d.vertex.PoseStack;import org.joml.Matrix4f;import com.mojang.authlib.GameProfile;
public class SourceDeathCameraReopenOracle {
 static int id;
 static class Probe extends Player{
  Probe(ServerLevel w){super(w,new GameProfile(UUID.nameUUIDFromBytes(("death-camera-reopen-"+id++).getBytes(java.nio.charset.StandardCharsets.UTF_8)),"NativeQA"));GameType.SURVIVAL.updatePlayerAbilities(getAbilities());}
  public GameType gameMode(){return GameType.SURVIVAL;}
 }
 static void matrix(PrintWriter out,Matrix4f m){float[] r=new float[16];m.get(r);for(float x:r)out.printf(Locale.ROOT,"\t%.9g",x);out.println();}
 static void fields(PrintWriter out,int at,String phase,Probe p){out.printf(Locale.ROOT,"S\t%d\t%s\t%d\t%d\t%d\t%.9g\t%d\t%.9g\t%b%n",at,phase,p.deathTime,p.hurtTime,p.hurtDuration,p.getHurtDir(),p.tickCount,p.getHealth(),p.isRemoved());}
 static void poses(PrintWriter out,int at,String phase,Probe p,GameRenderer gr,GameRenderState grstate,Method m)throws Exception{
  for(float partial:new float[]{0,.5f}){var c=new CameraRenderState();c.entityRenderState=new CameraEntityRenderState();var e=c.entityRenderState;e.isLiving=true;e.isDeadOrDying=p.isDeadOrDying();e.deathTime=p.deathTime+partial;e.hurtTime=p.hurtTime-partial;e.hurtDuration=p.hurtDuration;e.hurtDir=p.getHurtDir();grstate.optionsRenderState.damageTiltStrength=1;var pose=new PoseStack();m.invoke(gr,c,pose);out.printf(Locale.ROOT,"M\t%d\t%s\t%.9g",at,phase,partial);matrix(out,pose.last().pose());}
 }
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var access=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-death-camera-reopen");var srv=GameTestServer.create(Thread.currentThread(),access,ServerPacksSource.createPackRepository(access),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);
  for(int x=6;x<=10;x++)for(int z=6;z<=10;z++){w.setBlock(new BlockPos(x,110,z),Blocks.STONE.defaultBlockState(),2);for(int y=111;y<=145;y++)w.setBlock(new BlockPos(x,y,z),Blocks.AIR.defaultBlockState(),2);}
  var uf=sun.misc.Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(sun.misc.Unsafe)uf.get(null);var gr=(GameRenderer)u.allocateInstance(GameRenderer.class);var grstate=new GameRenderState();var gs=GameRenderer.class.getDeclaredField("gameRenderState");gs.setAccessible(true);gs.set(gr,grstate);var m=GameRenderer.class.getDeclaredMethod("bobHurt",CameraRenderState.class,PoseStack.class);m.setAccessible(true);
  try(var out=new PrintWriter(a[0])){
   for(int at:new int[]{0,5,10,19,20}){
    var p=new Probe(w);p.setPos(8.5,142,8.5);p.setYRot(-107);p.setHealth(1);p.setDeltaMovement(Vec3.ZERO);int landing=0;
    for(int t=1;t<=100;t++){Vec3 pre=p.position();w.tickNonPassenger(p);if(!p.isDeadOrDying())p.updateFallDistanceAndCheckFallDamageForClientControlledEntity(p.position().subtract(pre),p.onGround());if(p.isDeadOrDying()){landing=t;break;}}
    if(landing==0||p.deathTime!=0||p.hurtTime!=10)throw new IllegalStateException("source lethal fixture did not land as expected");
    for(int t=0;t<at;t++)if(!p.isRemoved())w.tickNonPassenger(p);
    fields(out,at,"before",p);poses(out,at,"before",p,gr,grstate,m);
    var value=TagValueOutput.createWithContext(ProblemReporter.DISCARDING,w.registryAccess());p.saveWithoutId(value);var tag=value.buildResult();out.printf("N\t%d\t%s%n",at,tag.toString());
    var re=new Probe(w);re.load(TagValueInput.create(ProblemReporter.DISCARDING,w.registryAccess(),tag));fields(out,at,"loaded",re);poses(out,at,"loaded",re,gr,grstate,m);
   }
  }System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}