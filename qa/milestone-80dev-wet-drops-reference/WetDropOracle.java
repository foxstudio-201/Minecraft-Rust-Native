import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.item.*;import net.minecraft.world.entity.item.ItemEntity;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.properties.BlockStateProperties;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.core.*;import net.minecraft.tags.FluidTags;import java.nio.file.*;import java.util.*;import java.io.*;
public class WetDropOracle{
 public static void main(String[]a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var access=LevelStorageSource.createDefault(Path.of(a[0])).createAccess("synthetic-wet-drop");var server=GameTestServer.create(Thread.currentThread(),access,ServerPacksSource.createPackRepository(access),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(server);var w=server.overworld();for(int cx=0;cx<=1;cx++)for(int cz=0;cz<=1;cz++)w.getChunk(cx,cz);
 var delay=ItemEntity.class.getDeclaredField("pickupDelay");delay.setAccessible(true);var hp=ItemEntity.class.getDeclaredField("health");hp.setAccessible(true);
 try(var out=new PrintWriter(a[1])){
 for(int k=0;k<9;k++){
 boolean lava=k>=6;int layer=(k==1||k==3||k==7)?101:103;
 for(int x=1;x<=14;x++)for(int z=1;z<=14;z++)for(int y=100;y<=108;y++){
 BlockState b=Blocks.AIR.defaultBlockState();if(y==100)b=Blocks.STONE.defaultBlockState();else if(y<=layer){
 int l=k==2?(x%8):k==3?4:k==4?1:k==5?(z%6):k==7?3:0;
 b=(lava?Blocks.LAVA:Blocks.WATER).defaultBlockState().setValue(BlockStateProperties.LEVEL,l);}
 w.getChunk(0,0).setBlockState(new BlockPos(x,y,z),b,Block.UPDATE_SKIP_ON_PLACE);}
 double x=8.5,y=k==1?101.95:k==3?102.2:k==4?104.5:101.25,z=8.5,dx=k%2==1?.04:0,dy=k%2==1?-.15:0,dz=k==5?.07:0;
 var e=new ItemEntity(w,x,y,z,new ItemStack(k==6||k==7?Items.NETHERITE_INGOT:Items.DIRT,1),dx,dy,dz);e.setDefaultPickUpDelay();
 out.printf("I\t%d\t%d\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g%n",k,e.getId()%4,x,y,z,dx,dy,dz);
 for(int t=0;t<100;t++){e.tickCount++;e.tick();var v=e.getDeltaMovement();out.printf("T\t%d\t%d\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%b\t%d\t%d\t%.17g\t%.17g\t%d\t%b%n",k,t,e.getX(),e.getY(),e.getZ(),v.x,v.y,v.z,e.onGround(),delay.getInt(e),e.getAge(),e.getFluidHeight(FluidTags.WATER),e.getFluidHeight(FluidTags.LAVA),hp.getInt(e),e.isRemoved());if(e.isRemoved())break;}
 }
 }System.exit(0);}catch(Throwable t){t.printStackTrace();System.exit(1);}}
}

