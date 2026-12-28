import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.server.level.*;import net.minecraft.core.*;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.level.block.state.properties.BlockStateProperties;import net.minecraft.world.level.material.*;import net.minecraft.world.item.*;import net.minecraft.util.RandomSource;import java.nio.file.*;import java.util.*;import java.io.*;
public class LichenInteractionOracle{
 static final Direction[] DIR={Direction.NORTH,Direction.EAST,Direction.SOUTH,Direction.WEST,Direction.UP,Direction.DOWN};
 static BlockState with(int mask,boolean wet){var s=Blocks.GLOW_LICHEN.defaultBlockState().setValue(BlockStateProperties.WATERLOGGED,wet);for(int i=0;i<6;i++)s=s.setValue(MultifaceBlock.getFaceProperty(DIR[i]),(mask&(1<<i))!=0);return s;}
 static int mask(BlockState s){int n=0;for(int i=0;i<6;i++)if(s.getValue(MultifaceBlock.getFaceProperty(DIR[i])))n|=1<<i;return n;}
 public static void main(String[]a)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=net.minecraft.world.level.storage.LevelStorageSource.createDefault(Path.of(a[1])).createAccess("lichen-interaction");var srv=net.minecraft.gametest.framework.GameTestServer.create(Thread.currentThread(),acc,net.minecraft.server.packs.repository.ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=net.minecraft.gametest.framework.GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);var p=new BlockPos(8,101,8);var l=(GlowLichenBlock)Blocks.GLOW_LICHEN;var water=(SimpleWaterloggedBlock)l;
 try(var out=new PrintWriter(a[0])){
 for(int mask=0;mask<64;mask++)for(boolean wet:new boolean[]{false,true}){
   for(Direction d:DIR)w.setBlock(p.relative(d),Blocks.STONE.defaultBlockState(),2);
   for(int kind=0;kind<3;kind++){var s=with(mask,wet);w.setBlock(p,s,2);FluidState f=kind==0?Fluids.WATER.getSource():kind==1?Fluids.WATER.getFlowing(3):Fluids.LAVA.getSource();boolean can=water.canPlaceLiquid(null,w,p,s,f),placed=water.placeLiquid(w,p,s,f);out.printf("W\t%d\t%b\t%d\t%b\t%b\t%d%n",mask,wet,kind,can,placed,Block.getId(w.getBlockState(p)));}
   var s=with(mask,wet);w.setBlock(p,s,2);var bucket=water.pickupBlock(null,w,p,s);out.printf("B\t%d\t%b\t%b\t%d%n",mask,wet,bucket.is(Items.WATER_BUCKET),Block.getId(w.getBlockState(p)));
 }
 // Controlled 5x5x5 neighborhoods: each directional source face has its stone support;
 // same-position/same-plane/wrap-around potential varies by exact deterministic arrangement.
 for(int m:new int[]{1,2,4,8,16,32,3,5,10,21,42,63})for(boolean wet:new boolean[]{false,true})for(int scene=0;scene<6;scene++)for(int seed=0;seed<5;seed++){
  for(int x=-2;x<=2;x++)for(int y=-2;y<=2;y++)for(int z=-2;z<=2;z++)w.setBlock(p.offset(x,y,z),Blocks.AIR.defaultBlockState(),2);
  for(int f=0;f<6;f++)if((m&(1<<f))!=0)w.setBlock(p.relative(DIR[f]),Blocks.STONE.defaultBlockState(),2);
  if(scene==1)for(Direction d:DIR)w.setBlock(p.relative(d),Blocks.STONE.defaultBlockState(),2);
  if(scene==2||scene==3)for(int x=-1;x<=1;x++)for(int z=-1;z<=1;z++)w.setBlock(p.offset(x,-1,z),Blocks.STONE.defaultBlockState(),2);
  if(scene==3)for(int x=-1;x<=1;x++)for(int z=-1;z<=1;z++)w.setBlock(p.offset(x,0,z),Blocks.WATER.defaultBlockState(),2);
  if(scene==4)for(int y=-1;y<=1;y++)for(int z=-1;z<=1;z++)w.setBlock(p.offset(-1,y,z),Blocks.STONE.defaultBlockState(),2);
  if(scene==5)for(int f=0;f<6;f++)if((m&(1<<f))==0)w.setBlock(p.relative(DIR[f]),Blocks.DIRT.defaultBlockState(),2);
  // The center state and original support are authoritative after scene setup.
  for(int f=0;f<6;f++)if((m&(1<<f))!=0)w.setBlock(p.relative(DIR[f]),Blocks.STONE.defaultBlockState(),2);
  var s=with(m,wet);w.setBlock(p,s,2);var r=RandomSource.create(seed);boolean valid=l.isValidBonemealTarget(w,p,s,BonemealSource.INTERACTION),success=l.isBonemealSuccess(w,r,p,s,BonemealSource.INTERACTION);
  if(valid&&success)l.performBonemeal(w,r,p,s,BonemealSource.INTERACTION);
  var cells=new ArrayList<String>();for(int x=-2;x<=2;x++)for(int y=-2;y<=2;y++)for(int z=-2;z<=2;z++){var b=w.getBlockState(p.offset(x,y,z));if(b.is(Blocks.GLOW_LICHEN))cells.add(String.format(Locale.ROOT,"%d,%d,%d,%d",x,y,z,Block.getId(b)));}
  out.printf("M\t%d\t%b\t%d\t%d\t%b\t%b\t%d\t%s%n",m,wet,scene,seed,valid,success,r.nextLong(),String.join(";",cells));
 }
 }System.exit(0);}
}

