import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.item.*;import net.minecraft.world.entity.item.ItemEntity;import net.minecraft.world.level.block.*;import net.minecraft.core.*;import java.nio.file.*;import java.util.*;import java.io.*;
public class MergeCadenceOracle{
 public static void main(String[]a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var access=LevelStorageSource.createDefault(Path.of(a[0])).createAccess("merge-cadence");var server=GameTestServer.create(Thread.currentThread(),access,ServerPacksSource.createPackRepository(access),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(server);var w=server.overworld();for(int cx=0;cx<=1;cx++)for(int cz=0;cz<=1;cz++)w.getChunk(cx,cz);
 for(int x=2;x<=13;x++)for(int z=2;z<=13;z++)for(int y=100;y<=105;y++)w.getChunk(0,0).setBlockState(new BlockPos(x,y,z),y==100?Blocks.STONE.defaultBlockState():Blocks.AIR.defaultBlockState(),Block.UPDATE_SKIP_ON_PLACE);
 var delay=ItemEntity.class.getDeclaredField("pickupDelay");delay.setAccessible(true);
 try(var o=new PrintWriter(a[1])){
 for(int k=0;k<3;k++){double x=k==1?8.9:8.5,x2=k==2?11.5:k==1?9.25:8.6,dx=k==1?.07:0;
 var p=new ItemEntity(w,x,101,8.5,new ItemStack(Items.DIRT,2),dx,0,0);var q=new ItemEntity(w,x2,101,8.5,new ItemStack(Items.DIRT,3),0,0,0);p.setDefaultPickUpDelay();q.setDefaultPickUpDelay();w.addFreshEntity(p);w.addFreshEntity(q);
 o.printf("I\t%d\t%d\t%d\t%.17g\t%.17g\t%.17g%n",k,p.getId()%4,q.getId()%4,x,x2,dx);
 for(int t=1;t<=45;t++){if(!p.isRemoved()){p.tickCount++;p.tick();}if(!q.isRemoved()){q.tickCount++;q.tick();}
 o.printf("T\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%b\t%b%n",k,t,p.getItem().getCount(),q.getItem().getCount(),p.getAge(),q.getAge(),delay.getInt(p),delay.getInt(q),p.isRemoved(),q.isRemoved());}
 if(!p.isRemoved())p.discard();if(!q.isRemoved())q.discard();
 }
 }System.exit(0);}catch(Throwable t){t.printStackTrace();System.exit(1);}}
}
