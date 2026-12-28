import java.io.*;import java.nio.file.*;import java.util.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.server.network.*;import net.minecraft.network.protocol.Packet;import io.netty.channel.ChannelFutureListener;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.entity.*;import net.minecraft.world.item.*;import net.minecraft.world.item.context.BlockPlaceContext;import net.minecraft.world.InteractionHand;import net.minecraft.world.phys.*;import net.minecraft.world.phys.shapes.CollisionContext;import net.minecraft.world.ticks.*;import net.minecraft.core.*;import net.minecraft.util.RandomSource;import net.minecraft.world.level.levelgen.LegacyRandomSource;import java.util.concurrent.atomic.AtomicLong;import com.mojang.authlib.GameProfile;import sun.misc.Unsafe;
public class SourceCrackingIceLifecycleOracle{
 static class Sink extends ServerGamePacketListenerImpl {Sink(){super(null,null,null,null);}@Override public void send(Packet<?> p){}@Override public void send(Packet<?> p,ChannelFutureListener f){}}
 static long peek(RandomSource r)throws Exception{var f=LegacyRandomSource.class.getDeclaredField("seed");f.setAccessible(true);var c=new LegacyRandomSource(0);((AtomicLong)f.get(c)).set(((AtomicLong)f.get(r)).get());return c.nextLong();}
 public static void main(String[]a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(Unsafe)uf.get(null);var setmode=ServerPlayerGameMode.class.getDeclaredMethod("setGameModeForPlayer",GameType.class,GameType.class);setmode.setAccessible(true);
 var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-cracking-ice-lifecycle");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);var p=new BlockPos(15,112,8);var target=p.east();var red=Blocks.REDSTONE_BLOCK.defaultBlockState();var ticks=w.getBlockTicks();var area=new net.minecraft.world.level.levelgen.structure.BoundingBox(10,105,3,20,120,13);
 var player=new ServerPlayer(srv,w,new GameProfile(new UUID(0,4242),"NativeQA"),ClientInformation.createDefault());player.connection=(Sink)u.allocateInstance(Sink.class);setmode.invoke(player.gameMode,GameType.SURVIVAL,GameType.SURVIVAL);player.setPos(target.getX()+.5,target.getY()+2.1,target.getZ()+.5);w.getEntityManager().updateChunkStatus(new ChunkPos(0,0),FullChunkStatus.ENTITY_TICKING);w.getEntityManager().updateChunkStatus(new ChunkPos(1,0),FullChunkStatus.ENTITY_TICKING);w.addNewPlayer(player);
 var frost=Blocks.FROSTED_ICE;var brittle=Blocks.BRITTLE_ICE;var prop=CrackingIceBlock.AGE;var air=Blocks.AIR.defaultBlockState();
 var light=w.getChunkSource().getLightEngine();
 var tickCheck=LevelTicks.class.getDeclaredField("tickCheck");tickCheck.setAccessible(true);tickCheck.set(ticks,(java.util.function.LongPredicate)(chunk->true));
 var tm=ServerLevel.class.getDeclaredField("serverLevelData");tm.setAccessible(true);var time=(net.minecraft.world.level.storage.ServerLevelData)tm.get(w);var tickBlock=ServerLevel.class.getDeclaredMethod("tickBlock",BlockPos.class,Block.class);tickBlock.setAccessible(true);
 try(var out=new PrintWriter(a[0])){
 for(int age=0;age<4;age++)for(int type=0;type<2;type++){
 var b=type==0?frost:brittle;var st=b.defaultBlockState().setValue(prop,age);
 for(var n:new Block[]{Blocks.ICE,frost,brittle,Blocks.PACKED_ICE,Blocks.BLUE_ICE,Blocks.GLASS,Blocks.STONE,Blocks.AIR})for(int na=0;na<(n==frost||n==brittle?4:1);na++){
 var ns=n.defaultBlockState();if(n==frost||n==brittle)ns=ns.setValue(prop,na);
 out.printf("V\t%d\t%d\t%d\t%b%n",Block.getId(st),Block.getId(ns),na,Block.shouldRenderFace(st,ns,Direction.EAST));
 }
 }
 // Initial placement actual onPlace, scheduled delay and RNG.
 for(int type=0;type<2;type++)for(int age=0;age<4;age++)for(int seed:new int[]{0,17,2641}){
 var b=type==0?frost:brittle;w.setBlock(target,air,2|16|32);ticks.clearArea(area);w.getRandom().setSeed(seed);
 w.setBlock(target,b.defaultBlockState().setValue(prop,age),3);
 out.printf("P\t%d\t%d\t%d\t%d\t%d\t%d%n",type,age,seed,Block.getId(w.getBlockState(target)),delay(w,target,b),peek(w.getRandom()));
 }
 // Frosted scheduled callback, actual source light access with controlled DataLayer.
 int cid=0;
 for(int level:new int[]{0,10,15})for(int neighbors:new int[]{0,4,6})for(int age=0;age<4;age++)for(int seed:new int[]{0,17}){
 for(int dx=-2;dx<=2;dx++)for(int dy=-2;dy<=2;dy++)for(int dz=-2;dz<=2;dz++)w.setBlock(target.offset(dx,dy,dz),air,2|16|32);
 w.setBlock(target,frost.defaultBlockState().setValue(prop,age),2|16|32);
 int ni=0;for(var d:Direction.values())if(ni++<neighbors)w.setBlock(target.relative(d),frost.defaultBlockState().setValue(prop,0),2|16|32);
 ticks.clearArea(area);w.getFluidTicks().clearArea(area);
 for(var lt:new LightLayer[]{LightLayer.SKY,LightLayer.BLOCK}){var layer=new net.minecraft.world.level.chunk.DataLayer(0);layer.set(target.getX()&15,target.getY()&15,target.getZ()&15,lt==LightLayer.BLOCK?level:0);light.queueSectionData(lt,SectionPos.of(target),layer);}
 light.tryScheduleUpdate();int observed=w.getBrightness(LightLayer.BLOCK,target);for(int t=0;t<100&&observed!=level;t++){Thread.sleep(5);light.tryScheduleUpdate();observed=w.getBrightness(LightLayer.BLOCK,target);}
 w.getRandom().setSeed(seed);int rawBrightness=w.getMaxLocalRawBrightness(target);var st=w.getBlockState(target);st.tick(w,target,w.getRandom());
 out.printf("F\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d%n",cid,level,observed,rawBrightness,neighbors,age,seed,st.getLightDampening(),Block.getId(w.getBlockState(target)),delay(w,target,frost),peek(w.getRandom()));
 for(var d:Direction.values()){var pos=target.relative(d);out.printf("N\t%d\t%s\t%d\t%d%n",cid,d,Block.getId(w.getBlockState(pos)),delay(w,pos,frost));}cid++;
 }
 // Real source Player stepOn, pending tick gating and terminal propagation. Actual scheduled tick queue.
 for(int age=0;age<4;age++)for(int adjacent:new int[]{0,2,6}){
 for(int dx=-2;dx<=2;dx++)for(int dy=-2;dy<=2;dy++)for(int dz=-2;dz<=2;dz++)w.setBlock(target.offset(dx,dy,dz),air,2|16|32);
 w.setBlock(target,brittle.defaultBlockState().setValue(prop,age),2|16|32);
 int ni=0;for(var d:Direction.values())if(ni++<adjacent)w.setBlock(target.relative(d),brittle.defaultBlockState().setValue(prop,0),2|16|32);
 ticks.clearArea(area);w.getFluidTicks().clearArea(area);w.getRandom().setSeed(2641);player.setPos(target.getX()+.5,target.getY()+1,target.getZ()+.5);player.setOnGround(true);
 for(int t=0;t<=25;t++){
 if(w.getBlockState(target).is(brittle))brittle.stepOn(w,target,w.getBlockState(target),player);
 if(t==0||t==1||t==23||t==24||t==25){out.printf("S\t%d\t%d\t%d\t%d\t%d\t%d%n",age,adjacent,t,Block.getId(w.getBlockState(target)),delay(w,target,brittle),peek(w.getRandom()));for(var d:Direction.values()){var pos=target.relative(d);out.printf("A\t%d\t%d\t%d\t%s\t%d\t%d%n",age,adjacent,t,d,Block.getId(w.getBlockState(pos)),delay(w,pos,brittle));}}
 time.setGameTime(w.getGameTime()+1);ticks.tick(w.getGameTime(),1000,(pos,b)->{try{tickBlock.invoke(w,pos,b);}catch(Exception ex){throw new RuntimeException(ex);}});
 }
 }
 }
 System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
 static int delay(ServerLevel w,BlockPos p,Block b){var c=(LevelChunkTicks<Block>)w.getChunk(p).getBlockTicks();return c.getAll().filter(t->t.pos().equals(p)&&t.type()==b).mapToInt(t->(int)(t.triggerTick()-w.getGameTime())).findFirst().orElse(-1);}
}