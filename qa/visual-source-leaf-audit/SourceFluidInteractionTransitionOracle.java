import java.io.*;import java.nio.file.*;import java.util.*;import java.lang.reflect.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.core.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.entity.*;import net.minecraft.world.level.material.*;import net.minecraft.world.phys.*;import net.minecraft.tags.FluidTags;import com.mojang.authlib.GameProfile;import net.minecraft.client.*;import net.minecraft.client.renderer.Projection;
public class SourceFluidInteractionTransitionOracle {
 static final BlockPos O=new BlockPos(15,160,8);
 static Field f(Class<?> c,String n)throws Exception{var v=c.getDeclaredField(n);v.setAccessible(true);return v;}
 static void raw(ServerLevel w,BlockPos p,BlockState st){w.getChunk(p.getX()>>4,p.getZ()>>4).getSection(w.getSectionIndex(p.getY())).setBlockState(p.getX()&15,p.getY()&15,p.getZ()&15,st);}
 static BlockState water(int lv){return Blocks.WATER.defaultBlockState().setValue(BlockStateProperties.LEVEL,lv);}
 static String xyz(Vec3 v){return String.format(Locale.ROOT,"%.17g\t%.17g\t%.17g",v.x,v.y,v.z);}
 public static void main(String[]a)throws Exception{Locale.setDefault(Locale.ROOT);SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("synthetic-fluid-transition");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);
 var p=new ServerPlayer(srv,w,new GameProfile(new UUID(0,4242),"NativeQA"),ClientInformation.createDefault());
 // Original Camera classifier with original source level, controlled optics (no client window or GPU).
 var u=(sun.misc.Unsafe)f(sun.misc.Unsafe.class,"theUnsafe").get(null);var client=(Minecraft)u.allocateInstance(Minecraft.class);f(Minecraft.class,"instance").set(null,client);var opts=(Options)u.allocateInstance(Options.class);f(Minecraft.class,"options").set(client,opts);var fov=(OptionInstance<?>)u.allocateInstance(OptionInstance.class);f(Options.class,"fov").set(opts,fov);f(OptionInstance.class,"value").set(fov,70);
 var cam=new Camera();f(Camera.class,"minecraft").set(cam,client);f(Camera.class,"level").set(cam,w);var projection=(Projection)f(Camera.class,"projection").get(cam);projection.setupPerspective(.05f,2048f,70,1280f,720f);var rot=Camera.class.getDeclaredMethod("setRotation",float.class,float.class);rot.setAccessible(true);rot.invoke(cam,0f,0f);var pos=Camera.class.getDeclaredMethod("setPosition",Vec3.class);pos.setAccessible(true);var fog=Camera.class.getDeclaredMethod("calculateFogType");fog.setAccessible(true);
 try(var out=new PrintWriter(a[0])){int n=0;for(int scene=0;scene<3;scene++)for(int pose=0;pose<2;pose++)for(int moving=0;moving<2;moving++){
  // Deep source pool with sloping east edge or shallow flowing source; third scene wet slab at east edge.
  for(int x=-3;x<=4;x++)for(int y=-3;y<=2;y++)for(int z=-2;z<=2;z++){var q=O.offset(x,y,z);BlockState st=y==-3?Blocks.STONE.defaultBlockState():Blocks.AIR.defaultBlockState();
   if(scene!=1 && y==-1 && x>=0&&x<=2)st=water(0);
   if(y==0&&x>=0&&x<=2)st=water(scene==1?6:(x==0?0:x==1?3:6));
   if(scene==1&&y==-1)st=Blocks.STONE.defaultBlockState();
   if(scene==2&&x==1&&y==0)st=Block.stateById(16004);
   raw(w,q,st);out.printf("S\t%d\t%d\t%d\t%d\t%d%n",n,x,y,z,Block.getId(st));}
  p.setPose(pose==0?Pose.STANDING:Pose.SWIMMING);p.setYRot(0);p.setXRot(0);p.setDeltaMovement(moving==0?Vec3.ZERO:new Vec3(.001,.01,-.001));
  var interaction=new EntityFluidInteraction();f(Entity.class,"fluidInteraction").set(p,interaction);
  double eye=p.getEyeHeight();double h=water(scene==1?6:0).getFluidState().getHeightForCamera(w,O);
  // Consecutive controlled position samples, maintaining one actual fluid interaction object and accumulated current.
  // Deliberate controlled trajectory, not a source integrated movement or collision claim.
  double[][] samples={{-.8,161.1},{-.31,160.2},{-.29,160.2},{.5,160.2},{.5,160+h-eye+.05},{.5,160+h-eye+.000001},{.5,160+h-eye},{.5,160+h-eye-.000001},{.5,160+h-eye-.05},{.5,160+h-eye-.2},{.5,160+h-eye-.05},{.5,160+h-eye+.05},{.5,160.2},{1.5,160.1},{2.5,160.05},{3.31,160.2},{3.8,161.1}};
  for(int t=0;t<samples.length;t++){p.tickCount=t;p.setPos(O.getX()+samples[t][0],samples[t][1],O.getZ()+.5);Vec3 before=p.getDeltaMovement();boolean touch=interaction.update(p,false);interaction.applyCurrentsTo(p);Vec3 eyePos=p.getEyePosition();pos.invoke(cam,eyePos);var medium=(FogType)fog.invoke(cam);var cp=BlockPos.containing(eyePos);var fs=w.getFluidState(cp);
   out.printf("T\t%d\t%d\t%d\t%d\t%d\t%s\t%.17g\t%s\t%b\t%b\t%b\t%b\t%b\t%.17g\t%.17g\t%s\t%s\t%d\t%.17g\t%.17g%n",n,scene,pose,moving,t,xyz(p.position()),p.getEyeY(),xyz(before),touch,p.isInWater(),p.isInLava(),p.isEyeInFluid(FluidTags.WATER),p.isEyeInFluid(FluidTags.LAVA),p.getFluidHeight(FluidTags.WATER),p.getFluidHeight(FluidTags.LAVA),xyz(p.getDeltaMovement()),medium.name(),Block.getId(w.getBlockState(cp)),fs.getHeight(w,cp),fs.getHeightForCamera(w,cp));}
  n++;}
 out.printf("END\t%d%n",n);}
 System.exit(0);}
}
