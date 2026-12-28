import java.io.*;import java.util.*;import java.nio.file.*;import java.lang.reflect.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.entity.*;import net.minecraft.world.entity.player.Player;import net.minecraft.world.phys.*;import net.minecraft.core.*;import net.minecraft.client.*;import net.minecraft.client.player.*;import net.minecraft.client.entity.ClientAvatarState;import net.minecraft.network.syncher.SynchedEntityData;import net.minecraft.sounds.SoundEvent;import com.mojang.authlib.GameProfile;import sun.misc.Unsafe;
public class SourceLocalPlayerDeathTravelCameraOracle {
 static int id;static class Template extends Player{Template(ServerLevel w){super(w,new GameProfile(UUID.nameUUIDFromBytes(("local-player-cpu-template-"+id++).getBytes(java.nio.charset.StandardCharsets.UTF_8)),"NativeQA"));GameType.SURVIVAL.updatePlayerAbilities(getAbilities());}public GameType gameMode(){return GameType.SURVIVAL;}}
 static class Local extends LocalPlayer{
  Local(){super(null,null,null,null,null,null,false,null,null);}
  @Override public GameType gameMode(){return GameType.SURVIVAL;}
  @Override public void playSound(SoundEvent s,float v,float p){}
 }
 static void put(Class<?> c,Object o,String n,Object v)throws Exception{var f=c.getDeclaredField(n);f.setAccessible(true);f.set(o,v);}
 static Local local(Unsafe u,ServerLevel w,Minecraft mc)throws Exception{
  var template=new Template(w);var l=(Local)u.allocateInstance(Local.class);
  // Populate only inherited entity/player state via normal original Player constructor. Collision world is explicitly server fixture; not a live ClientLevel or network client.
  for(Class<?> c=Player.class;c!=Object.class;c=c.getSuperclass())for(var f:c.getDeclaredFields())if(!Modifier.isStatic(f.getModifiers())){f.setAccessible(true);f.set(l,f.get(template));}
  put(SynchedEntityData.class,l.getEntityData(),"entity",l);
  put(AbstractClientPlayer.class,l,"clientAvatarState",new ClientAvatarState());put(LocalPlayer.class,l,"minecraft",mc);put(LocalPlayer.class,l,"input",new ClientInput());
  return l;
 }
 static float fe(Camera c,String n)throws Exception{var f=Camera.class.getDeclaredField(n);f.setAccessible(true);return f.getFloat(c);} static void cameraRows(PrintWriter out,String label,int t,Camera c,Method align)throws Exception{c.tick();for(float partial:new float[]{0,.5f,1}){align.invoke(c,partial);var r=c.rotation();out.printf(Locale.ROOT,"C\t%s\t%d\t%.9g\t%s\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g%n",label,t,partial,vec(c.position()),fe(c,"eyeHeightOld"),fe(c,"eyeHeight"),r.x,r.y,r.z,r.w);}} static String vec(Vec3 v){return String.format(Locale.ROOT,"%.12f\t%.12f\t%.12f",v.x,v.y,v.z);}
 static void row(PrintWriter o,String c,String phase,int t,Local p){var d=p.getDimensions(p.getPose());o.printf(Locale.ROOT,"T\t%s\t%s\t%d\t%s\t%s\t%.9g\t%d\t%d\t%d\t%.9g\t%s\t%.9g\t%.9g\t%.9g\t%b\t%b%n",c,phase,t,vec(p.position()),vec(p.getDeltaMovement()),p.getHealth(),p.deathTime,p.hurtTime,p.hurtDuration,p.getHurtDir(),p.getPose(),d.width(),d.height(),p.getEyeHeight(),p.onGround(),p.isRemoved());}
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(Unsafe)uf.get(null);
  var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-local-player-death-travel-camera");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);
  for(int x=6;x<=10;x++)for(int z=6;z<=10;z++){w.setBlock(new BlockPos(x,110,z),Blocks.STONE.defaultBlockState(),2);for(int y=111;y<=145;y++)w.setBlock(new BlockPos(x,y,z),Blocks.AIR.defaultBlockState(),2);}
  var mc=(Minecraft)u.allocateInstance(Minecraft.class);var opt=(Options)u.allocateInstance(Options.class);put(Options.class,opt,"cameraType",CameraType.FIRST_PERSON);put(Minecraft.class,mc,"options",opt);var scale=(OptionInstance<?>)u.allocateInstance(OptionInstance.class);put(OptionInstance.class,scale,"value",Double.valueOf(1));put(Options.class,opt,"fovEffectScale",scale);var align=Camera.class.getDeclaredMethod("alignWithEntity",float.class);align.setAccessible(true);
  try(var out=new PrintWriter(a[0])){
   for(String c:new String[]{"ground","air","air-horizontal"}){var p=local(u,w,mc);p.setPos(8.5,c.equals("ground")?111:130,8.5);p.setYRot(-107);p.setOnGround(c.equals("ground"));p.setDeltaMovement(c.equals("ground")?Vec3.ZERO:new Vec3(c.equals("air-horizontal")?.15:0,-.3,c.equals("air-horizontal")?.1:0));
    var cam=new Camera();var gr=(net.minecraft.client.renderer.GameRenderer)u.allocateInstance(net.minecraft.client.renderer.GameRenderer.class);put(net.minecraft.client.renderer.GameRenderer.class,gr,"mainCamera",cam);put(Minecraft.class,mc,"gameRenderer",gr);put(Camera.class,cam,"minecraft",mc);put(Camera.class,cam,"level",w);cam.setEntity(p);put(Camera.class,cam,"eyeHeight",p.getEyeHeight());put(Camera.class,cam,"eyeHeightOld",p.getEyeHeight());p.xo=p.getX();p.yo=p.getY();p.zo=p.getZ();p.yRotO=p.getYRot();p.xRotO=p.getXRot();p.hurtTo(1);row(out,c,"before",0,p);p.handleDamageEvent(w.damageSources().fall());row(out,c,"damage_event",0,p);p.hurtTo(0);row(out,c,"hp_zero",0,p);p.handleEntityEvent((byte)3);row(out,c,"event3",0,p);cameraRows(out,c,0,cam,align);
    // Actual original Player.travel dispatch on LocalPlayer class and actual loaded collision world, zero input. No fabricated full aiStep/network tick, do not advance fake death timers.
    for(int t=1;t<=8;t++){p.xo=p.getX();p.yo=p.getY();p.zo=p.getZ();p.yRotO=p.getYRot();p.xRotO=p.getXRot();p.travel(Vec3.ZERO);row(out,c,"travel",t,p);cameraRows(out,c,t,cam,align);}
   }
  }System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}