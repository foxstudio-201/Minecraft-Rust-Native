import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.server.level.*;import net.minecraft.core.*;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.item.*;import net.minecraft.world.item.context.BlockPlaceContext;import net.minecraft.world.InteractionHand;import net.minecraft.world.phys.*;import java.nio.file.*;import java.util.*;import java.io.*;import com.mojang.authlib.GameProfile;
public class LichenPlacementOracle{
 static final Direction[] DIR={Direction.NORTH,Direction.EAST,Direction.SOUTH,Direction.WEST,Direction.UP,Direction.DOWN};
 static int index(Direction d){for(int i=0;i<6;i++)if(DIR[i]==d)return i;throw new AssertionError();}
 public static void main(String[]a)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=net.minecraft.world.level.storage.LevelStorageSource.createDefault(Path.of(a[1])).createAccess("lichen-placement");var srv=net.minecraft.gametest.framework.GameTestServer.create(Thread.currentThread(),acc,net.minecraft.server.packs.repository.ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=net.minecraft.gametest.framework.GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);
 var player=new ServerPlayer(srv,w,new GameProfile(UUID.fromString("00000000-0000-0000-0000-000000000001"),"Fixture"),ClientInformation.createDefault());
 var pos=new BlockPos(8,101,8);var item=new ItemStack(Items.GLOW_LICHEN);
 try(var out=new PrintWriter(a[0])){
 for(float yaw:new float[]{-360,-270,-225,-180,-135,-90,-45,0,22.5f,45,90,135,180,270,360})for(float pitch:new float[]{-90,-60,-45,-30,0,30,45,60,90}){
  player.setYRot(yaw);player.setYHeadRot(yaw);player.setXRot(pitch);out.printf(Locale.ROOT,"O\t%.5f\t%.5f",yaw,pitch);for(Direction d:Direction.orderedByNearest(player))out.printf("\t%d",index(d));out.println();}
 for(float yaw:new float[]{-135,-90,-45,0,45,90,135,180})for(float pitch:new float[]{-70,-25,0,25,70})for(int wet:new int[]{0,1})for(int mask:new int[]{0,1,5,22,63}){
  player.setYRot(yaw);player.setYHeadRot(yaw);player.setXRot(pitch);for(int i=0;i<6;i++)w.setBlock(pos.relative(DIR[i]),Blocks.STONE.defaultBlockState(),2);
  BlockState b=Blocks.GLOW_LICHEN.defaultBlockState().setValue(net.minecraft.world.level.block.state.properties.BlockStateProperties.WATERLOGGED,wet!=0);
  for(int i=0;i<6;i++)b=b.setValue(MultifaceBlock.getFaceProperty(DIR[i]),(mask&(1<<i))!=0);w.setBlock(pos,b,2);
  for(int f=0;f<6;f++){
   var hit=new BlockHitResult(Vec3.atCenterOf(pos),DIR[f],pos,false);var ctx=new BlockPlaceContext(player,InteractionHand.MAIN_HAND,item,hit);var got=Blocks.GLOW_LICHEN.getStateForPlacement(ctx);
   out.printf(Locale.ROOT,"P\t%.5f\t%.5f\t%d\t%d\t%d\t%b\t%d,%d,%d\t%s%n",yaw,pitch,wet,mask,f,ctx.replacingClickedOnBlock(),ctx.getClickedPos().getX()-pos.getX(),ctx.getClickedPos().getY()-pos.getY(),ctx.getClickedPos().getZ()-pos.getZ(),got==null?"none":Integer.toString(Block.getId(got)));}
 }
 }System.exit(0);}
}


