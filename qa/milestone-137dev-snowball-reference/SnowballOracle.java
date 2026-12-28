import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.entity.projectile.throwableitemprojectile.Snowball;import net.minecraft.world.item.*;import net.minecraft.world.phys.Vec3;import net.minecraft.core.BlockPos;import java.util.*;import java.io.*;import java.nio.file.*;
public class SnowballOracle {
 static void set(ServerLevel w,int x,int y,int z, net.minecraft.world.level.block.Block b){w.setBlock(new BlockPos(x,y,z),b.defaultBlockState(),2);}
 static void sample(PrintWriter out,ServerLevel w,int id,Vec3 pos,Vec3 velocity,int ticks,boolean water,boolean wall,boolean floor){
  for(int x=-2;x<20;x++)for(int z=-2;z<20;z++)for(int y=95;y<119;y++)set(w,x,y,z,water?Blocks.WATER:Blocks.AIR);
  if(wall)for(int y=95;y<119;y++)for(int z=-2;z<20;z++)set(w,5,y,z,Blocks.STONE);
  if(floor)for(int x=-2;x<20;x++)for(int z=-2;z<20;z++)set(w,x,99,z,Blocks.STONE);
  var s=new Snowball(w,pos.x,pos.y,pos.z,new ItemStack(Items.SNOWBALL));s.setDeltaMovement(velocity);w.addFreshEntity(s);
  for(int t=0;t<=ticks;t++){
   var p=s.position();var v=s.getDeltaMovement();
   out.printf(Locale.ROOT,"%d\t%d\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%b\t%b%n",id,t,p.x,p.y,p.z,v.x,v.y,v.z,s.isInWater(),s.isRemoved());
   if(s.isRemoved())break;s.tick();
  }
  s.discard();
 }
 public static void main(String[]a)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("snowball");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();for(int x=-1;x<=1;x++)for(int z=-1;z<=1;z++)w.getChunk(x,z);
 try(var out=new PrintWriter(a[0])){
 sample(out,w,0,new Vec3(0.5,110,0.5),new Vec3(.9,.2,.35),10,false,false,false);
 sample(out,w,1,new Vec3(0.5,110,0.5),new Vec3(-.2,.3,.4),10,false,false,false);
 sample(out,w,2,new Vec3(.5,110,.5),new Vec3(.9,.2,.35),10,true,false,false);
 sample(out,w,3,new Vec3(.5,110,.5),new Vec3(1.5,0,0),10,false,true,false);
 sample(out,w,4,new Vec3(.5,102,.5),new Vec3(.3,-1,.15),10,false,false,true);
 }System.exit(0);
 }
}
