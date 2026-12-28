import java.io.*;import java.util.*;import java.nio.file.*;import java.lang.reflect.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.entity.*;import net.minecraft.world.entity.player.Player;import net.minecraft.world.phys.*;import net.minecraft.core.*;import net.minecraft.client.*;import net.minecraft.client.player.*;import net.minecraft.client.entity.ClientAvatarState;import net.minecraft.network.syncher.SynchedEntityData;import net.minecraft.sounds.SoundEvent;import com.mojang.authlib.GameProfile;import sun.misc.Unsafe;
public class SourceLocalHumanoidExtractOracle {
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
 static String vec(Vec3 v){return String.format(Locale.ROOT,"%.12f\t%.12f\t%.12f",v.x,v.y,v.z);}
 static void row(PrintWriter o,String c,String phase,int t,Local p){var d=p.getDimensions(p.getPose());o.printf(Locale.ROOT,"T\t%s\t%s\t%d\t%s\t%s\t%.9g\t%d\t%d\t%d\t%.9g\t%s\t%.9g\t%.9g\t%.9g\t%b\t%b%n",c,phase,t,vec(p.position()),vec(p.getDeltaMovement()),p.getHealth(),p.deathTime,p.hurtTime,p.hurtDuration,p.getHurtDir(),p.getPose(),d.width(),d.height(),p.getEyeHeight(),p.onGround(),p.isRemoved());}
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(Unsafe)uf.get(null);
  var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-local-humanoid-extract");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);
  for(int x=6;x<=10;x++)for(int z=6;z<=10;z++){w.setBlock(new BlockPos(x,110,z),Blocks.STONE.defaultBlockState(),2);for(int y=111;y<=145;y++)w.setBlock(new BlockPos(x,y,z),Blocks.AIR.defaultBlockState(),2);}
  var mc=(Minecraft)u.allocateInstance(Minecraft.class);var opt=(Options)u.allocateInstance(Options.class);put(Options.class,opt,"cameraType",CameraType.FIRST_PERSON);put(Minecraft.class,mc,"options",opt);
  var method=LivingEntity.class.getDeclaredMethod("updateSwimAmount");method.setAccessible(true);
  try(var out=new PrintWriter(a[0])){
   for(boolean omni:new boolean[]{false,true})for(String c:new String[]{"walk_stop","air_vertical","air_horizontal","pose_swim_ramp","stair_diagonal","death_stop"}) {
    var p=local(u,w,mc); p.setPos(8.5,111,8.5);p.setOnGround(!c.startsWith("air"));p.setHealth(20);
    for(int t=0;t<32;t++){
     double dx=0,dy=0,dz=0;
     if(c.equals("walk_stop")&&t>=1&&t<=12)dx=t<=6?.08:.28;
     if(c.equals("air_vertical")&&t>0&&t<=12)dy=t<=6?.3:-.3;
     if(c.equals("air_horizontal")&&t>0&&t<=12){dx=.13;dy=t<=6?.3:-.3;dz=.07;}
     if(c.equals("stair_diagonal")&&t>0&&t<=12){dx=.16;dy=.1;dz=.16;}
     if(c.equals("pose_swim_ramp")&&t>0&&t<=22){dx=.11;dy=.04;dz=.16;}
     if(c.equals("death_stop")&&t>0&&t<=12)dx=.15;
     p.setPose(c.equals("pose_swim_ramp")&&t>=4&&t<18?Pose.SWIMMING:(c.equals("pose_swim_ramp")&&t>=18&&t<22?Pose.CROUCHING:Pose.STANDING));
     p.xo=p.getX();p.yo=p.getY();p.zo=p.getZ();p.setPos(p.xo+dx,p.yo+dy,p.zo+dz);p.tickCount=t;
     if(c.equals("death_stop")&&t==8)p.setHealth(0);
     put(LocalPlayer.class,p,"crouching",p.getPose()==Pose.CROUCHING && t%2==0);method.invoke(p);p.calculateEntityAnimation(omni);
     for(float part:new float[]{0,.25f,.5f,.75f,1}){
      var a0=p.walkAnimation;var st=new net.minecraft.client.renderer.entity.state.AvatarRenderState();net.minecraft.client.renderer.entity.HumanoidMobRenderer.extractHumanoidRenderState(p,st,part,new net.minecraft.client.renderer.item.ItemModelResolver(null));out.printf(Locale.ROOT,"H\t%s\t%b\t%d\t%.9g\t%b\t%b\t%b\t%b\t%.9g\t%.9g\t%s\t%s%n",c,omni,t,part,st.isCrouching,st.isVisuallySwimming,st.isFallFlying,st.isPassenger,st.swimAmount,st.speedValue,st.mainArm,st.useItemHand);
      out.printf(Locale.ROOT,"W\t%s\t%b\t%d\t%.9g\t%.12f\t%.12f\t%.12f\t%s\t%b\t%b\t%b\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%b\t%.9g%n",c,omni,t,part,p.getX()-p.xo,p.getY()-p.yo,p.getZ()-p.zo,p.getPose(),p.isVisuallySwimming(),p.isCrouching(),p.isAlive(),a0.speed(),a0.speed(part),a0.position(),a0.position(part),p.getSwimAmount(part),p.getEyeHeight(),a0.isMoving(),t+part);
     }
    }
   }  }System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}