import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.world.level.block.*;import net.minecraft.world.level.material.Fluids;import net.minecraft.core.*;import net.minecraft.world.level.levelgen.structure.BoundingBox;import java.nio.file.*;import java.util.*;import java.io.*;
public class SourceAzaleaWaterFlagsOracle {
 public static void main(String[] a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-azalea-water-flags");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);
  var p=new BlockPos(16,115,8);var adj=p.west();var area=new BoundingBox(13,112,5,19,118,11);try(var out=new PrintWriter(a[0])){
   for(int flags:new int[]{18,19})for(boolean already:new boolean[]{false,true})for(boolean replace:new boolean[]{false,true}){
    for(int x=13;x<=19;x++)for(int y=112;y<=118;y++)for(int z=5;z<=11;z++)w.setBlock(new BlockPos(x,y,z),Blocks.AIR.defaultBlockState(),50);
    w.setBlock(p,Blocks.WATER.defaultBlockState(),50);if(already)w.setBlock(adj,Blocks.OAK_LOG.defaultBlockState(),50);w.getBlockTicks().clearArea(area);w.getFluidTicks().clearArea(area);
    boolean before=w.getFluidTicks().hasScheduledTick(p,Fluids.WATER);boolean changed=w.setBlock(adj,Blocks.OAK_LOG.defaultBlockState(),flags);boolean after=w.getFluidTicks().hasScheduledTick(p,Fluids.WATER);
    if(replace)w.setBlock(p,Blocks.AZALEA_LEAVES.defaultBlockState().setValue(LeavesBlock.WATERLOGGED,true),18);
    boolean end=w.getFluidTicks().hasScheduledTick(p,Fluids.WATER);out.printf("C\t%d\t%b\t%b\t%b\t%b\t%b\t%b\t%s%n",flags,already,replace,before,changed,after,end,w.getBlockState(p));
   }
  }System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}