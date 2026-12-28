import java.io.*;import java.nio.file.*;import java.util.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.server.network.*;import net.minecraft.network.protocol.Packet;import io.netty.channel.ChannelFutureListener;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.entity.*;import net.minecraft.world.item.*;import net.minecraft.world.item.context.BlockPlaceContext;import net.minecraft.world.InteractionHand;import net.minecraft.world.phys.*;import net.minecraft.world.phys.shapes.CollisionContext;import net.minecraft.world.ticks.*;import net.minecraft.core.*;import net.minecraft.util.RandomSource;import net.minecraft.world.level.levelgen.LegacyRandomSource;import java.util.concurrent.atomic.AtomicLong;import com.mojang.authlib.GameProfile;import sun.misc.Unsafe;
public class SourceCrackingIceQueueMotionOracleV2{
 static class Sink extends ServerGamePacketListenerImpl {Sink(){super(null,null,null,null);}@Override public void send(Packet<?> p){}@Override public void send(Packet<?> p,ChannelFutureListener f){}}
 static long peek(RandomSource r)throws Exception{var f=LegacyRandomSource.class.getDeclaredField("seed");f.setAccessible(true);var c=new LegacyRandomSource(0);((AtomicLong)f.get(c)).set(((AtomicLong)f.get(r)).get());return c.nextLong();}
 public static void main(String[]a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(Unsafe)uf.get(null);var setmode=ServerPlayerGameMode.class.getDeclaredMethod("setGameModeForPlayer",GameType.class,GameType.class);setmode.setAccessible(true);
 var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-cracking-ice-queue-motion-v2");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);var p=new BlockPos(15,112,8);var target=p.east();var red=Blocks.REDSTONE_BLOCK.defaultBlockState();var ticks=w.getBlockTicks();var area=new net.minecraft.world.level.levelgen.structure.BoundingBox(10,105,3,20,120,13);
 var player=new ServerPlayer(srv,w,new GameProfile(new UUID(0,4242),"NativeQA"),ClientInformation.createDefault());player.connection=(Sink)u.allocateInstance(Sink.class);setmode.invoke(player.gameMode,GameType.SURVIVAL,GameType.SURVIVAL);player.setPos(target.getX()+.5,target.getY()+2.1,target.getZ()+.5);w.getEntityManager().updateChunkStatus(new ChunkPos(0,0),FullChunkStatus.ENTITY_TICKING);w.getEntityManager().updateChunkStatus(new ChunkPos(1,0),FullChunkStatus.ENTITY_TICKING);w.addNewPlayer(player);
 var frost=Blocks.FROSTED_ICE;var brittle=Blocks.BRITTLE_ICE;var prop=CrackingIceBlock.AGE;var air=Blocks.AIR.defaultBlockState();
 var ft=w.getFluidTicks();var tickCheck=LevelTicks.class.getDeclaredField("tickCheck");tickCheck.setAccessible(true);tickCheck.set(ticks,(java.util.function.LongPredicate)(chunk->true));tickCheck.set(ft,(java.util.function.LongPredicate)(chunk->true));
 var tm=ServerLevel.class.getDeclaredField("serverLevelData");tm.setAccessible(true);var time=(net.minecraft.world.level.storage.ServerLevelData)tm.get(w);var tickBlock=ServerLevel.class.getDeclaredMethod("tickBlock",BlockPos.class,Block.class);tickBlock.setAccessible(true);
 var tickFluid=ServerLevel.class.getDeclaredMethod("tickFluid",BlockPos.class,net.minecraft.world.level.material.Fluid.class);tickFluid.setAccessible(true);
 try(var out=new PrintWriter(a[0])){
 // Real chunk NBT pack/parse/unpack pending checks. No full world restart.
 for(int scene=0;scene<4;scene++){
 for(int dx=-2;dx<=2;dx++)for(int dy=-2;dy<=2;dy++)for(int dz=-2;dz<=2;dz++)w.setBlock(target.offset(dx,dy,dz),air,2|16|32);
 ticks.clearArea(area);ft.clearArea(area);w.getRandom().setSeed(2641);
 if(scene==0)w.setBlock(target,frost.defaultBlockState().setValue(prop,2),3);
 if(scene==1||scene==2){w.setBlock(target,brittle.defaultBlockState().setValue(prop,scene==1?1:3),2|16|32);player.setPos(target.getX()+.5,target.getY()+1,target.getZ()+.5);player.setOnGround(true);brittle.stepOn(w,target,w.getBlockState(target),player);}
 if(scene==3){w.setBlock(target,Blocks.WATER.defaultBlockState(),3);w.setBlockAndUpdate(target.west(),Blocks.BLUE_ICE.defaultBlockState());}
 var c=w.getChunk(target);var packed=net.minecraft.world.level.chunk.storage.SerializableChunkData.copyOf(w,c).write();var parsed=net.minecraft.world.level.chunk.storage.SerializableChunkData.parse(w,net.minecraft.world.level.chunk.PalettedContainerFactory.create(w.registryAccess()),packed);
 var bt=new LevelChunkTicks<Block>(parsed.packedTicks().blocks());bt.unpack(w.getGameTime());var ftt=new LevelChunkTicks<net.minecraft.world.level.material.Fluid>(parsed.packedTicks().fluids());ftt.unpack(w.getGameTime());
 out.printf("C\t%d\t%d\t%d\t%d\t%d%n",scene,w.getGameTime(),Block.getId(w.getBlockState(target)),bt.count(),ftt.count());
 for(var t:bt.getAll().filter(t->t.pos().equals(target)).toList())out.printf("Q\t%d\tB\t%s\t%d\t%s%n",scene,net.minecraft.core.registries.BuiltInRegistries.BLOCK.getKey(t.type()),t.triggerTick()-w.getGameTime(),t.priority());
 for(var t:ftt.getAll().filter(t->t.pos().equals(target)).toList())out.printf("Q\t%d\tF\t%s\t%d\t%s%n",scene,net.minecraft.core.registries.BuiltInRegistries.FLUID.getKey(t.type()),t.triggerTick()-w.getGameTime(),t.priority());
 for(int i=0;i<=25;i++){if(i==0||i==4||i==5||i==23||i==24||i==25)out.printf("T\t%d\t%d\t%d\t%b\t%b\t%b\t%d%n",scene,i,Block.getId(w.getBlockState(target)),ticks.hasScheduledTick(target,frost),ticks.hasScheduledTick(target,brittle),ft.hasScheduledTick(target,net.minecraft.world.level.material.Fluids.WATER),peek(w.getRandom()));
 time.setGameTime(w.getGameTime()+1);ticks.tick(w.getGameTime(),1000,(pos,b)->{try{tickBlock.invoke(w,pos,b);}catch(Exception ex){throw new RuntimeException(ex);}});ft.tick(w.getGameTime(),1000,(pos,b)->{try{tickFluid.invoke(w,pos,b);}catch(Exception ex){throw new RuntimeException(ex);}});}
 }
 // Actual move dispatch, ground contact vs edge over stone vs above air. Reinitialize every case.
 for(int age=0;age<4;age++)for(int control=0;control<6;control++){
 for(int dx=-2;dx<=2;dx++)for(int dy=-2;dy<=2;dy++)for(int dz=-2;dz<=2;dz++)w.setBlock(target.offset(dx,dy,dz),air,2|16|32);
 w.setBlock(target,brittle.defaultBlockState().setValue(prop,age),2|16|32);w.setBlock(target.east(),Blocks.STONE.defaultBlockState(),2|16|32);w.setBlock(target.west(),Blocks.STONE.defaultBlockState(),2|16|32);
 ticks.clearArea(area);ft.clearArea(area);w.getRandom().setSeed(2641);
 double xx=target.getX()+new double[]{.5,.95,1.05,1.35,.5,.5}[control],yy=target.getY()+(control==5?1.5:1.0);
 player.setPos(xx,yy,target.getZ()+.5);player.setOnGround(false);player.setShiftKeyDown(control==4);
 double dx=0,dy=-.08;player.move(MoverType.SELF,new Vec3(dx,dy,0));player.applyEffectsFromBlocks(new Vec3(xx,yy,target.getZ()+.5),player.position());
 out.printf("M\t%d\t%d\t%.9f\t%.9f\t%.9f\t%.9f\t%b\t%s\t%d\t%b\t%d%n",age,control,xx,yy,player.getX(),player.getY(),player.onGround(),player.getOnPosLegacy(),Block.getId(w.getBlockState(target)),ticks.hasScheduledTick(target,brittle),peek(w.getRandom()));
 }
 }
 System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}