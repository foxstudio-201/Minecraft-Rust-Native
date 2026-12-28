import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.item.*;import net.minecraft.world.entity.item.ItemEntity;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.core.*;import java.nio.file.*;import java.util.*;import java.io.*;
public class DropLifeOracle{
 public static void main(String[]a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var access=LevelStorageSource.createDefault(Path.of(a[0])).createAccess("synthetic-drop-life");var server=GameTestServer.create(Thread.currentThread(),access,ServerPacksSource.createPackRepository(access),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(server);var w=server.overworld();for(int cx=0;cx<=1;cx++)for(int cz=0;cz<=1;cz++)w.getChunk(cx,cz);
 var delay=ItemEntity.class.getDeclaredField("pickupDelay");delay.setAccessible(true);var age=ItemEntity.class.getDeclaredField("age");age.setAccessible(true);var hp=ItemEntity.class.getDeclaredField("health");hp.setAccessible(true);var target=ItemEntity.class.getDeclaredField("target");target.setAccessible(true);
 var merge=ItemEntity.class.getDeclaredMethod("tryToMerge",ItemEntity.class);merge.setAccessible(true);var can=ItemEntity.class.getDeclaredMethod("isMergable");can.setAccessible(true);var rng=new Random(2641);
 try(var out=new PrintWriter(a[1])){
 for(int k=0;k<4;k++){
 for(int x=2;x<=13;x++)for(int z=2;z<=13;z++)for(int y=100;y<=105;y++)w.getChunk(0,0).setBlockState(new BlockPos(x,y,z),y==100?Blocks.STONE.defaultBlockState():y<=103?Blocks.LAVA.defaultBlockState():Blocks.AIR.defaultBlockState(),Block.UPDATE_SKIP_ON_PLACE);
 var e=new ItemEntity(w,8.5,101.25,8.5,new ItemStack(k==3?Items.NETHERITE_INGOT:Items.DIRT,1),0,0,0);e.setDefaultPickUpDelay();
 out.printf("I\t%d\t%d%n",k,e.getId()%4);
 for(int t=0;t<45;t++){
 if(t==1&&(k==1||k==2)){for(int x=2;x<=13;x++)for(int z=2;z<=13;z++)for(int y=101;y<=103;y++)w.getChunk(0,0).setBlockState(new BlockPos(x,y,z),k==1?Blocks.AIR.defaultBlockState():Blocks.WATER.defaultBlockState(),Block.UPDATE_SKIP_ON_PLACE);}
 e.tickCount++;e.tick();var v=e.getDeltaMovement();out.printf("T\t%d\t%d\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%b\t%d\t%d\t%d\t%d\t%b%n",k,t,e.getX(),e.getY(),e.getZ(),v.x,v.y,v.z,e.onGround(),delay.getInt(e),e.getAge(),hp.getInt(e),e.getRemainingFireTicks(),e.isRemoved());if(e.isRemoved())break;}
 }
 for(int k=0;k<512;k++){int c1=1+rng.nextInt(64),c2=1+rng.nextInt(64),a1=rng.nextInt(6000),a2=rng.nextInt(6000),d1=rng.nextInt(11),d2=rng.nextInt(11),id1=k%4==0?1:0,id2=k%7==0?1:0,owner1=k%5==0?1:0,owner2=k%6==0?1:0;
 ItemEntity e1=new ItemEntity(w,8.5,101.25,8.5,new ItemStack(id1==0?Items.DIRT:Items.STONE,c1),0,0,0),e2=new ItemEntity(w,8.5,101.25,8.5,new ItemStack(id2==0?Items.DIRT:Items.STONE,c2),0,0,0);
 age.setInt(e1,a1);age.setInt(e2,a2);delay.setInt(e1,d1);delay.setInt(e2,d2);if(owner1==1)target.set(e1,new UUID(0,1));if(owner2==1)target.set(e2,new UUID(0,1));
 if((boolean)can.invoke(e1)&&(boolean)can.invoke(e2))merge.invoke(e1,e2);
 out.printf("M\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%b\t%d\t%d\t%d\t%b%n",k,c1,c2,a1,a2,d1,d2,id1,id2,owner1,owner2,e1.getItem().getCount(),age.getInt(e1),delay.getInt(e1),e1.isRemoved(),e2.getItem().getCount(),age.getInt(e2),delay.getInt(e2),e2.isRemoved());}
 }System.exit(0);}catch(Throwable t){t.printStackTrace();System.exit(1);}}
}
