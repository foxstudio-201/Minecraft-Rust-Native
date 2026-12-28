import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.item.*;import net.minecraft.world.item.context.BlockPlaceContext;import net.minecraft.world.InteractionHand;import net.minecraft.world.phys.*;import net.minecraft.world.entity.item.ItemEntity;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import com.mojang.authlib.GameProfile;import java.util.*;import java.io.*;import java.nio.file.*;
public class DripleafRuntimeOracle{
 static int id(BlockState s){return Block.BLOCK_STATE_REGISTRY.getId(s);}
 public static void main(String[]a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("source-dripleaf-runtime");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);var player=new ServerPlayer(srv,w,new GameProfile(UUID.fromString("00000000-0000-0000-0000-000000000001"),"Fixture"),ClientInformation.createDefault());player.getAbilities().instabuild=false;
 var p=new BlockPos(15,111,8);var head=Blocks.BIG_DRIPLEAF.defaultBlockState();var stem=Blocks.BIG_DRIPLEAF_STEM.defaultBlockState();
 var wet=BlockStateProperties.WATERLOGGED;var facing=BlockStateProperties.HORIZONTAL_FACING;
 try(var out=new PrintWriter(a[0])){
 var soils=List.of(Blocks.CLAY.defaultBlockState(),Blocks.MOSS_BLOCK.defaultBlockState(),Blocks.GRASS_BLOCK.defaultBlockState(),Blocks.DIRT.defaultBlockState(),Blocks.STONE.defaultBlockState(),Blocks.SAND.defaultBlockState(),Blocks.PALE_MOSS_BLOCK.defaultBlockState(),head.setValue(facing,Direction.WEST),stem.setValue(facing,Direction.EAST),Blocks.ROOTED_DIRT.defaultBlockState(),Blocks.FARMLAND.defaultBlockState(),Blocks.MUD.defaultBlockState(),Blocks.MUDDY_MANGROVE_ROOTS.defaultBlockState());
 var dests=List.of(Blocks.AIR.defaultBlockState(),Blocks.WATER.defaultBlockState(),Blocks.WATER.defaultBlockState().setValue(LiquidBlock.LEVEL,1),Blocks.LAVA.defaultBlockState(),Blocks.STONE.defaultBlockState());
 for(var soil:soils)for(var old:dests)for(int yaw:new int[]{0,90,180,270}){
  for(int y=-2;y<=4;y++)w.setBlock(p.above(y),Blocks.AIR.defaultBlockState(),2|16|32);
  w.setBlock(p.below(2),Blocks.CLAY.defaultBlockState(),2|16|32);w.setBlock(p.below(),soil,2|16|32);w.setBlock(p,old,2|16|32);
  player.setYRot(yaw);var item=new ItemStack(Items.BIG_DRIPLEAF,5);player.setItemInHand(InteractionHand.MAIN_HAND,item);var hit=new BlockHitResult(Vec3.atCenterOf(p.below()).add(0,.5,0),Direction.UP,p.below(),false);var result=((BlockItem)Items.BIG_DRIPLEAF).place(new BlockPlaceContext(player,InteractionHand.MAIN_HAND,item,hit));
  out.printf("P\t%d\t%d\t%d\t%b\t%d\t%d\t%d%n",id(soil),id(old),yaw,result.consumesAction(),id(w.getBlockState(p.below())),id(w.getBlockState(p)),item.getCount());
 }
 for(int mask=0;mask<8;mask++)for(int target=-1;target<=2;target++){
  for(int y=-1;y<=3;y++)w.setBlock(p.above(y),Blocks.AIR.defaultBlockState(),2|16|32);
  w.setBlock(p.below(),Blocks.CLAY.defaultBlockState(),2|16|32);for(int y=0;y<3;y++)w.setBlock(p.above(y),(y==2?head:stem).setValue(wet,(mask&(1<<y))!=0),2|16|32);
  var area=new AABB(p).inflate(3);for(var e:w.getEntitiesOfClass(ItemEntity.class,area))e.discard();
  var ticks=w.getBlockTicks();var tickCheck=net.minecraft.world.ticks.LevelTicks.class.getDeclaredField("tickCheck");tickCheck.setAccessible(true);tickCheck.set(ticks,(java.util.function.LongPredicate)(chunk->true));ticks.clearArea(new net.minecraft.world.level.levelgen.structure.BoundingBox(10,105,3,20,120,13));w.setBlockAndUpdate(p.above(target),Blocks.AIR.defaultBlockState());
  out.printf("R\t%d\t%d",mask,target);for(int y=0;y<3;y++)out.printf("\t%d",id(w.getBlockState(p.above(y))));out.printf("\t%d%n",w.getEntitiesOfClass(ItemEntity.class,area).size());var tm=ServerLevel.class.getDeclaredField("serverLevelData");tm.setAccessible(true);var timeData=(net.minecraft.world.level.storage.ServerLevelData)tm.get(w);var tickBlock=ServerLevel.class.getDeclaredMethod("tickBlock",BlockPos.class,Block.class);tickBlock.setAccessible(true);for(int step=1;step<=4;step++){int scheduled=0;for(int y=0;y<3;y++){var q=p.above(y);if(ticks.hasScheduledTick(q,Blocks.BIG_DRIPLEAF_STEM))scheduled|=1<<y;}timeData.setGameTime(w.getGameTime()+1);ticks.tick(w.getGameTime(),1000,(q,b)->{try{tickBlock.invoke(w,q,b);}catch(Exception e){throw new RuntimeException(e);}});out.printf("C\t%d\t%d\t%d\t%d",mask,target,step,scheduled);for(int y=0;y<3;y++)out.printf("\t%d",id(w.getBlockState(p.above(y))));out.printf("\t%d%n",w.getEntitiesOfClass(ItemEntity.class,area).size());}
 }
 for(var soil:soils)for(var upper:dests)for(boolean clickedStem:new boolean[]{false,true}){
  for(int y=-2;y<=4;y++)w.setBlock(p.above(y),Blocks.AIR.defaultBlockState(),2|16|32);
  w.setBlock(p.below(),soil,2|16|32);
  w.setBlock(p,stem.setValue(wet,true).setValue(facing,Direction.WEST),2|16|32);w.setBlock(p.above(),head.setValue(facing,Direction.WEST),2|16|32);w.setBlock(p.above(2),upper,2|16|32);
  var stack=new ItemStack(Items.BONE_MEAL,5);w.getRandom().setSeed(2641);boolean ok=BoneMealItem.growCrop(stack,w,clickedStem?p:p.above());out.printf("M\t%d\t%d\t%b\t%b\t%d\t%d\t%d\t%d\t%d%n",id(soil),id(upper),clickedStem,ok,stack.getCount(),id(w.getBlockState(p)),id(w.getBlockState(p.above())),id(w.getBlockState(p.above(2))),w.getRandom().nextLong());
 }
 for(var block:List.of(Blocks.BIG_DRIPLEAF,Blocks.BIG_DRIPLEAF_STEM))for(var state:block.getStateDefinition().getPossibleStates())for(var tool:List.of(Items.AIR,Items.SHEARS,Items.IRON_PICKAXE)){
  var stack=new ItemStack(tool);var drops=Block.getDrops(state,w,p,null,player,stack);int before=stack.getDamageValue();stack.mineBlock(w,state,p,player);out.printf("D\t%d\t%s\t%.9g\t%d\t%d",id(state),BuiltInRegistries.ITEM.getKey(tool),stack.getDestroySpeed(state),stack.getDamageValue()-before,drops.size());for(var d:drops)out.printf("\t%s,%d",BuiltInRegistries.ITEM.getKey(d.getItem()),d.getCount());out.println();
 }
 }
 System.exit(0);}catch(Throwable e){e.printStackTrace();System.exit(1);}}
}