import java.io.*;import java.util.*;import java.nio.file.*;import java.lang.reflect.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.*;import net.minecraft.world.entity.player.Player;import net.minecraft.util.ProblemReporter;import net.minecraft.world.level.material.FogType;
import net.minecraft.client.*;import net.minecraft.client.renderer.GameRenderer;import net.minecraft.client.renderer.state.GameRenderState;import net.minecraft.client.renderer.state.level.CameraRenderState;import net.minecraft.client.renderer.state.level.CameraEntityRenderState;import net.minecraft.client.renderer.Projection;import com.mojang.blaze3d.vertex.PoseStack;import org.joml.Matrix4f;import com.mojang.authlib.GameProfile;
public class SourceDeathCameraOracle {
 static int id;static class Probe extends Player{
  Probe(ServerLevel w){super(w,new GameProfile(UUID.nameUUIDFromBytes(("death-camera-"+id++).getBytes(java.nio.charset.StandardCharsets.UTF_8)),"NativeQA"));GameType.SURVIVAL.updatePlayerAbilities(getAbilities());}
  public GameType gameMode(){return GameType.SURVIVAL;}
 }
 static void put(Class<?> c,Object o,String n,Object v)throws Exception{var f=c.getDeclaredField(n);f.setAccessible(true);f.set(o,v);}
 static void matrix(PrintWriter out,Matrix4f m){float[] r=new float[16];m.get(r);for(float x:r)out.printf(Locale.ROOT,"\t%.9g",x);out.println();}
 static Matrix4f proj(float fov){var p=new Projection();p.setupPerspective(.05f,128f,fov,1280,720);return new Matrix4f().setPerspective(p.fov()*0.017453292f,p.width()/p.height(),p.zFar(),p.zNear(),false);}
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var access=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-death-camera");var srv=GameTestServer.create(Thread.currentThread(),access,ServerPacksSource.createPackRepository(access),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();
  var uf=sun.misc.Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(sun.misc.Unsafe)uf.get(null);
  var mc=(Minecraft)u.allocateInstance(Minecraft.class);var options=(Options)u.allocateInstance(Options.class);var scale=(OptionInstance<?>)u.allocateInstance(OptionInstance.class);put(Options.class,options,"fovEffectScale",scale);put(Minecraft.class,mc,"options",options);
  var camera=(Camera)u.allocateInstance(Camera.class);put(Camera.class,camera,"minecraft",mc);
  var gr=(GameRenderer)u.allocateInstance(GameRenderer.class);var grstate=new GameRenderState();put(GameRenderer.class,gr,"gameRenderState",grstate);
  var m=GameRenderer.class.getDeclaredMethod("bobHurt",CameraRenderState.class,PoseStack.class);m.setAccessible(true);
  var fm=Camera.class.getDeclaredMethod("modifyFovBasedOnDeathOrFluid",float.class,float.class);fm.setAccessible(true);
  try(var out=new PrintWriter(a[0])){
   int k=0;var p=new Probe(w);p.setPos(8.5,110,8.5);put(Camera.class,camera,"entity",p);
   for(boolean dead:new boolean[]{false,true})for(int dt:new int[]{0,1,2,5,10,15,19,20,21,40})for(float partial:new float[]{0,.25f,.5f,.75f,.999f})for(double fv:new double[]{0,.5,1})for(float fov:new float[]{60,70,90})for(var fog:new FogType[]{FogType.NONE,FogType.WATER,FogType.LAVA}){
     p.setHealth(dead?0:20);p.deathTime=dt;put(OptionInstance.class,scale,"value",fv);put(Camera.class,camera,"fogType",fog);
     float result=(float)fm.invoke(camera,partial,fov);var c=new CameraRenderState();c.entityRenderState=new CameraEntityRenderState();var e=c.entityRenderState;e.isLiving=true;e.isDeadOrDying=dead;e.deathTime=dt+partial;e.hurtTime=-1;e.hurtDuration=10;grstate.optionsRenderState.damageTiltStrength=1;
     var pose=new PoseStack();m.invoke(gr,c,pose);out.printf(Locale.ROOT,"F\t%d\t%b\t%d\t%.9g\t%.9g\t%.9g\t%s\t%.9g%n",k,dead,dt,partial,fv,fov,fog,result);out.printf("R\t%d",k);matrix(out,pose.last().pose());out.printf("P\t%d",k);matrix(out,proj(result).mul(pose.last().pose()));k++;
   }
   k=0;for(boolean dead:new boolean[]{false,true})for(int dt:new int[]{0,5,20,40})for(int ht:new int[]{0,1,5,10})for(float partial:new float[]{0,.5f,.999f})for(float direction:new float[]{-90,0,45,180})for(double strength:new double[]{0,.5,1}){
    var c=new CameraRenderState();c.entityRenderState=new CameraEntityRenderState();var e=c.entityRenderState;e.isLiving=true;e.isDeadOrDying=dead;e.deathTime=dt+partial;e.hurtTime=ht-partial;e.hurtDuration=10;e.hurtDir=direction;grstate.optionsRenderState.damageTiltStrength=strength;
    var pose=new PoseStack();m.invoke(gr,c,pose);out.printf(Locale.ROOT,"H\t%d\t%b\t%d\t%d\t%.9g\t%.9g\t%.9g",k++,dead,dt,ht,partial,direction,strength);matrix(out,pose.last().pose());
   }
   for(int at:new int[]{5,10,19,20}){var d=new Probe(w);d.setPos(8.5,110,8.5);d.setHealth(1);d.hurtServer(w,w.damageSources().fall(),6);for(int t=0;t<=at;t++){if(t>0&&!d.isRemoved())w.tickNonPassenger(d);out.printf(Locale.ROOT,"T\t%d\t%d\t%d\t%d\t%.9g\t%b\t%s%n",at,t,d.deathTime,d.tickCount,d.getHealth(),d.isRemoved(),d.getRemovalReason());}var value=TagValueOutput.createWithContext(ProblemReporter.DISCARDING,w.registryAccess());d.saveWithoutId(value);var tag=value.buildResult();var re=new Probe(w);re.load(TagValueInput.create(ProblemReporter.DISCARDING,w.registryAccess(),tag));out.printf(Locale.ROOT,"S\t%d\t%d\t%d\t%.9g\t%d\t%b\t%s%n",at,d.deathTime,re.deathTime,re.getHealth(),re.tickCount,re.isRemoved(),tag.toString());}
  }System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}