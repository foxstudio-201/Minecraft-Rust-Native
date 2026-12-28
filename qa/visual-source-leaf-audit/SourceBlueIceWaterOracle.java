import java.io.*;import java.nio.file.*;import java.util.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.server.network.*;import net.minecraft.network.protocol.Packet;import io.netty.channel.ChannelFutureListener;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.entity.*;import net.minecraft.world.item.*;import net.minecraft.world.item.context.BlockPlaceContext;import net.minecraft.world.InteractionHand;import net.minecraft.world.phys.*;import net.minecraft.world.phys.shapes.CollisionContext;import net.minecraft.world.ticks.*;import net.minecraft.core.*;import net.minecraft.util.RandomSource;import net.minecraft.world.level.levelgen.LegacyRandomSource;import java.util.concurrent.atomic.AtomicLong;import com.mojang.authlib.GameProfile;import sun.misc.Unsafe;
public class SourceBlueIceWaterOracle{
 static class Sink extends ServerGamePacketListenerImpl {Sink(){super(null,null,null,null);}@Override public void send(Packet<?> p){}@Override public void send(Packet<?> p,ChannelFutureListener f){}}
 static long peek(RandomSource r)throws Exception{var f=LegacyRandomSource.class.getDeclaredField("seed");f.setAccessible(true);var c=new LegacyRandomSource(0);((AtomicLong)f.get(c)).set(((AtomicLong)f.get(r)).get());return c.nextLong();}
 public static void main(String[]a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(Unsafe)uf.get(null);var setmode=ServerPlayerGameMode.class.getDeclaredMethod("setGameModeForPlayer",GameType.class,GameType.class);setmode.setAccessible(true);
 var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-blue-ice-water");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);var p=new BlockPos(15,112,8);var target=p.east();var red=Blocks.REDSTONE_BLOCK.defaultBlockState();var ticks=w.getBlockTicks();var area=new net.minecraft.world.level.levelgen.structure.BoundingBox(10,105,3,20,120,13);
 var player=new ServerPlayer(srv,w,new GameProfile(new UUID(0,4242),"NativeQA"),ClientInformation.createDefault());player.connection=(Sink)u.allocateInstance(Sink.class);setmode.invoke(player.gameMode,GameType.SURVIVAL,GameType.SURVIVAL);player.setPos(target.getX()+.5,target.getY()+2.1,target.getZ()+.5);w.getEntityManager().updateChunkStatus(new ChunkPos(0,0),FullChunkStatus.ENTITY_TICKING);w.getEntityManager().updateChunkStatus(new ChunkPos(1,0),FullChunkStatus.ENTITY_TICKING);w.addNewPlayer(player);
 var blue=Blocks.BLUE_ICE.defaultBlockState();var air=Blocks.AIR.defaultBlockState();var frost=Blocks.FROSTED_ICE;var prop=CrackingIceBlock.AGE;
 var ft=w.getFluidTicks();
 try(var out=new PrintWriter(a[0])){
 // Water source and flowing level1,7,8,15. Real setBlock flags3/2.
 for(var d:Direction.values())for(int level:new int[]{0,1,7,8,15})for(int scene=0;scene<5;scene++){
 for(int dx=-2;dx<=2;dx++)for(int dy=-2;dy<=2;dy++)for(int dz=-2;dz<=2;dz++)w.setBlock(target.offset(dx,dy,dz),air,2|16|32);
 ticks.clearArea(area);ft.clearArea(area);w.getRandom().setSeed(17);
 var water=Blocks.WATER.defaultBlockState().setValue(BlockStateProperties.LEVEL,level);var adj=target.relative(d);
 if(scene==0){w.setBlock(adj,blue,2|16|32);w.setBlockAndUpdate(target,water);}
 if(scene>=1){w.setBlock(target,water,2|16|32); if(scene==1)ft.clearArea(area);if(scene==2)w.scheduleTick(target,water.getFluidState().getType(),3);if(scene==3||scene==4){ft.clearArea(area);w.setBlock(adj,blue,2|16|32);}
 if(scene<=2)w.setBlockAndUpdate(adj,blue);
 if(scene==4)w.setBlockAndUpdate(adj,air);
 }
 var st=w.getBlockState(target);var fluid=water.getFluidState().getType();
 out.printf("B\t%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d%n",d,level,scene,Block.getId(st),Block.getId(w.getBlockState(adj)),fluidDelay(w,target,fluid),delay(w,target,Blocks.BRITTLE_ICE),peek(w.getRandom()));
 }
 // Direct neighbor removal, same-block sparse cluster; second same neighbor control.
 for(int age=0;age<4;age++)for(int n=1;n<=3;n++)for(int scene=0;scene<2;scene++){
 for(int dx=-2;dx<=2;dx++)for(int dy=-2;dy<=2;dy++)for(int dz=-2;dz<=2;dz++)w.setBlock(target.offset(dx,dy,dz),air,2|16|32);
 w.setBlock(target,frost.defaultBlockState().setValue(prop,age),2|16|32);
 var dirs=new Direction[]{Direction.WEST,Direction.EAST,Direction.NORTH};for(int j=0;j<n;j++)w.setBlock(target.relative(dirs[j]),frost.defaultBlockState().setValue(prop,0),2|16|32);
 if(scene==1)w.setBlock(target.south(),Blocks.STONE.defaultBlockState(),2|16|32);
 ticks.clearArea(area);ft.clearArea(area);w.getRandom().setSeed(17);
 w.setBlockAndUpdate(scene==0?target.west():target.south(),air);
 out.printf("R\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d%n",age,n,scene,Block.getId(w.getBlockState(target)),Block.getId(w.getBlockState(target.east())),Block.getId(w.getBlockState(target.north())),delay(w,target,frost),fluidDelay(w,target,net.minecraft.world.level.material.Fluids.WATER),peek(w.getRandom()));
 }
 for(var b:new Block[]{Blocks.ICE,Blocks.FROSTED_ICE,Blocks.BRITTLE_ICE,Blocks.PACKED_ICE,Blocks.BLUE_ICE})for(int age=0;age<(b instanceof CrackingIceBlock?4:1);age++){
 var st=b.defaultBlockState();if(b instanceof CrackingIceBlock)st=st.setValue(prop,age);w.setBlock(target,st,2|16|32);
 out.printf("M\t%d\t%s\t%d\t%f\t%f\t%b\t%b\t%d%n",Block.getId(st),b,age,st.getDestroySpeed(w,target),b.getFriction(),st.isRandomlyTicking(),st.requiresCorrectToolForDrops(),st.getLightDampening());
 }
 }
 System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
 static int delay(ServerLevel w,BlockPos p,Block b){var c=(LevelChunkTicks<Block>)w.getChunk(p).getBlockTicks();return c.getAll().filter(t->t.pos().equals(p)&&t.type()==b).mapToInt(t->(int)(t.triggerTick()-w.getGameTime())).findFirst().orElse(-1);}
 static int fluidDelay(ServerLevel w,BlockPos p,net.minecraft.world.level.material.Fluid b){var c=(LevelChunkTicks<net.minecraft.world.level.material.Fluid>)w.getChunk(p).getFluidTicks();return c.getAll().filter(t->t.pos().equals(p)&&t.type()==b).mapToInt(t->(int)(t.triggerTick()-w.getGameTime())).findFirst().orElse(-1);}
}