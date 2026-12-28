import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.entity.projectile.throwableitemprojectile.Snowball;import net.minecraft.world.item.*;import net.minecraft.world.phys.Vec3;import net.minecraft.core.*;import java.util.*;import java.io.*;import java.nio.file.*;
public class SnowballFlowOracle{
 static void setup(ServerLevel w,int group){
  for(int x=0;x<=12;x++)for(int z=0;z<=12;z++)for(int y=100;y<=105;y++){
   var b=y==100?Blocks.STONE.defaultBlockState():y==101?Blocks.WATER.defaultBlockState().setValue(LiquidBlock.LEVEL,Math.min(7,Math.max(0,x-3))):Blocks.AIR.defaultBlockState();
   if(group==1&&y==101)b=Blocks.WATER.defaultBlockState().setValue(LiquidBlock.LEVEL,8);
   if(group==2&&y==102)b=Blocks.WATER.defaultBlockState().setValue(LiquidBlock.LEVEL,0);
   w.setBlock(new BlockPos(x,y,z),b,2);
  }
 }
 public static void main(String[]a)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("snowball-flow");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);
 try(var out=new PrintWriter(a[0])){for(int g=0;g<3;g++){setup(w,g);for(int k=0;k<3;k++){
 var pos=new Vec3(7.5,101.12+k*.21,7.5);var s=new Snowball(w,pos.x,pos.y,pos.z,new ItemStack(Items.SNOWBALL));s.setDeltaMovement(new Vec3(.03,.01,0));w.addFreshEntity(s);
 for(int t=0;t<=5;t++){var p=s.position();var v=s.getDeltaMovement();out.printf(Locale.ROOT,"%d\t%d\t%d\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%b\t%b%n",g,k,t,p.x,p.y,p.z,v.x,v.y,v.z,s.isInWater(),s.isRemoved());if(s.isRemoved())break;s.tick();}
 s.discard();
 }}}
 System.exit(0);}
}
