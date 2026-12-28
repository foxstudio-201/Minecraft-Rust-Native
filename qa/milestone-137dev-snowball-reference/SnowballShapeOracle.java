import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.entity.projectile.throwableitemprojectile.Snowball;import net.minecraft.world.item.*;import net.minecraft.world.phys.Vec3;import net.minecraft.core.*;import java.util.*;import java.io.*;import java.nio.file.*;
public class SnowballShapeOracle{
 public static void main(String[]a)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("snowball-shapes");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);
 var center=new BlockPos(8,101,8);for(int x=-3;x<=3;x++)for(int y=-3;y<=3;y++)for(int z=-3;z<=3;z++)w.setBlock(center.offset(x,y,z),Blocks.AIR.defaultBlockState(),2);
 var states=new BlockState[]{Blocks.STONE.defaultBlockState(),Blocks.OAK_SLAB.defaultBlockState().setValue(BlockStateProperties.SLAB_TYPE,SlabType.BOTTOM),Blocks.OAK_SLAB.defaultBlockState().setValue(BlockStateProperties.SLAB_TYPE,SlabType.TOP),Blocks.OAK_STAIRS.defaultBlockState().setValue(BlockStateProperties.HORIZONTAL_FACING,Direction.NORTH),Blocks.OAK_FENCE.defaultBlockState(),Blocks.SNOW.defaultBlockState().setValue(BlockStateProperties.LAYERS,4),Blocks.ICE_CRYSTAL.defaultBlockState().setValue(BlockStateProperties.FACING,Direction.UP)};
 try(var out=new PrintWriter(a[0])){
 for(int st=0;st<states.length;st++){w.setBlock(center,states[st],2);
 for(double y:new double[]{0.1,0.3,0.6,0.9,1.1,1.4})for(double z:new double[]{0.1,0.5,0.9}){
 var p=new Vec3(6.7,101+y,8+z);var v=new Vec3(2.5,0.03,0);var s=new Snowball(w,p.x,p.y,p.z,new ItemStack(Items.SNOWBALL));s.setDeltaMovement(v);w.addFreshEntity(s);s.tick();var q=s.position();out.printf(Locale.ROOT,"%d\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%b%n",st,p.x,p.y,p.z,v.x,v.y,v.z,q.x,q.y,q.z,s.isRemoved());s.discard();
 }
 } }
 System.exit(0);}
}
