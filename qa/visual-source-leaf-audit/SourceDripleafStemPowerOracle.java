import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.level.*;import net.minecraft.core.*;import net.minecraft.world.entity.*;import com.mojang.authlib.GameProfile;import java.nio.file.*;import java.io.*;import java.util.*;
public class SourceDripleafStemPowerOracle{
public static void main(String[]a){try{
SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-dripleaf-stem-power");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);var player=new ServerPlayer(srv,w,new GameProfile(UUID.fromString("00000000-0000-0000-0000-000000000001"),"Fixture"),ClientInformation.createDefault());var p=new BlockPos(15,112,8);var stemPos=p.below();var block=Blocks.REDSTONE_BLOCK.defaultBlockState();var ticks=w.getBlockTicks();var pred=net.minecraft.world.ticks.LevelTicks.class.getDeclaredField("tickCheck");pred.setAccessible(true);pred.set(ticks,(java.util.function.LongPredicate)(chunk->true));var tf=ServerLevel.class.getDeclaredField("serverLevelData");tf.setAccessible(true);var time=(net.minecraft.world.level.storage.ServerLevelData)tf.get(w);var tickBlock=ServerLevel.class.getDeclaredMethod("tickBlock",BlockPos.class,Block.class);tickBlock.setAccessible(true);var inside=BigDripleafBlock.class.getDeclaredMethod("entityInside",net.minecraft.world.level.block.state.BlockState.class,Level.class,BlockPos.class,Entity.class,InsideBlockEffectApplier.class,boolean.class);inside.setAccessible(true);
var area=new net.minecraft.world.level.levelgen.structure.BoundingBox(10,105,3,20,120,13);
try(var out=new PrintWriter(a[0])){int cases=0;for(Direction facing:List.of(Direction.NORTH,Direction.EAST,Direction.SOUTH,Direction.WEST))for(int scene=0;scene<5;scene++){
for(int dx=-2;dx<=2;dx++)for(int dz=-2;dz<=2;dz++)for(int dy=-2;dy<=2;dy++)w.setBlock(p.offset(dx,dy,dz),Blocks.AIR.defaultBlockState(),2|16|32);
var head=Blocks.BIG_DRIPLEAF.defaultBlockState().setValue(BlockStateProperties.HORIZONTAL_FACING,facing);var stem=Blocks.BIG_DRIPLEAF_STEM.defaultBlockState().setValue(BlockStateProperties.HORIZONTAL_FACING,facing);
w.setBlock(p.below(2),Blocks.CLAY.defaultBlockState(),2|16|32);w.setBlock(stemPos,stem,2|16|32);w.setBlock(p,head,2|16|32);ticks.clearArea(area);w.getRandom().setSeed(2641);var powerPos=scene==1||scene==3?p.east():stemPos.east();
if(scene==1||scene==2)w.setBlockAndUpdate(powerPos,block);
if(!w.getBlockState(p).canSurvive(w,p)||!w.getBlockState(stemPos).canSurvive(w,stemPos))throw new AssertionError("unsupported plant");
player.setPos(p.getX()+.5,p.getY()+.9375,p.getZ()+.5);player.setOnGround(true);inside.invoke(Blocks.BIG_DRIPLEAF,w.getBlockState(p),w,p,player,InsideBlockEffectApplier.NOOP,false);
out.printf("C\t%d\t%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d%n",cases,facing,scene,p.getX(),p.getY(),p.getZ(),powerPos.getX(),powerPos.getY(),powerPos.getZ());
for(int t=0;t<=140;t++){
if((scene==3||scene==4)&&t==5)w.setBlockAndUpdate(powerPos,block);
if(scene!=0&&t==8){w.setBlockAndUpdate(powerPos,Blocks.AIR.defaultBlockState());inside.invoke(Blocks.BIG_DRIPLEAF,w.getBlockState(p),w,p,player,InsideBlockEffectApplier.NOOP,false);}
if(t>0){time.setGameTime(w.getGameTime()+1);ticks.tick(w.getGameTime(),1000,(q,b)->{try{tickBlock.invoke(w,q,b);}catch(Exception e){throw new RuntimeException(e);}});}
var h=w.getBlockState(p);var st=w.getBlockState(stemPos);if(!h.is(Blocks.BIG_DRIPLEAF)||!st.is(Blocks.BIG_DRIPLEAF_STEM))throw new AssertionError("plant disappeared");var hbox=h.getCollisionShape(w,p);var sbox=st.getCollisionShape(w,stemPos);
out.printf("T\t%d\t%d\t%b\t%b\t%s\t%b\t%d\t%d\t%s\t%s%n",cases,t,w.hasNeighborSignal(p),w.hasNeighborSignal(stemPos),h.getValue(BlockStateProperties.TILT),ticks.hasScheduledTick(p,Blocks.BIG_DRIPLEAF),Block.getId(h),Block.getId(st),hbox.isEmpty()?"empty":hbox.bounds().toString(),sbox.isEmpty()?"empty":sbox.bounds().toString());
}
out.printf("R\t%d\t%d%n",cases,w.getRandom().nextLong());cases++;}
System.out.println("actual_original_alive_stem_head_power_cases="+cases+" ticks="+cases*141);}
System.exit(0);
}catch(Throwable e){e.printStackTrace();System.exit(1);}}
}