import java.io.*;import java.nio.file.*;import java.util.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.server.network.*;import net.minecraft.network.protocol.Packet;import io.netty.channel.ChannelFutureListener;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.entity.*;import net.minecraft.world.item.*;import net.minecraft.world.item.context.BlockPlaceContext;import net.minecraft.world.InteractionHand;import net.minecraft.world.phys.*;import net.minecraft.world.phys.shapes.CollisionContext;import net.minecraft.world.ticks.*;import net.minecraft.core.*;import net.minecraft.util.RandomSource;import net.minecraft.world.level.levelgen.LegacyRandomSource;import java.util.concurrent.atomic.AtomicLong;import com.mojang.authlib.GameProfile;import sun.misc.Unsafe;
public class SourceDryGrassRoofMealOracle{
 static class Sink extends ServerGamePacketListenerImpl {Sink(){super(null,null,null,null);}@Override public void send(Packet<?> p){}@Override public void send(Packet<?> p,ChannelFutureListener f){}}
 static long peek(RandomSource r)throws Exception{var f=LegacyRandomSource.class.getDeclaredField("seed");f.setAccessible(true);var c=new LegacyRandomSource(0);((AtomicLong)f.get(c)).set(((AtomicLong)f.get(r)).get());return c.nextLong();}
 public static void main(String[]a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(Unsafe)uf.get(null);var setmode=ServerPlayerGameMode.class.getDeclaredMethod("setGameModeForPlayer",GameType.class,GameType.class);setmode.setAccessible(true);
 var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-dry-grass-roof-meal");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);var p=new BlockPos(15,112,8);var target=p.east();var red=Blocks.REDSTONE_BLOCK.defaultBlockState();var ticks=w.getBlockTicks();var area=new net.minecraft.world.level.levelgen.structure.BoundingBox(10,105,3,20,120,13);
 var player=new ServerPlayer(srv,w,new GameProfile(new UUID(0,4242),"NativeQA"),ClientInformation.createDefault());player.connection=(Sink)u.allocateInstance(Sink.class);setmode.invoke(player.gameMode,GameType.SURVIVAL,GameType.SURVIVAL);player.setPos(target.getX()+.5,target.getY()+2.1,target.getZ()+.5);w.getEntityManager().updateChunkStatus(new ChunkPos(0,0),FullChunkStatus.ENTITY_TICKING);w.getEntityManager().updateChunkStatus(new ChunkPos(1,0),FullChunkStatus.ENTITY_TICKING);w.addNewPlayer(player);
 var air=Blocks.AIR.defaultBlockState();var sand=Blocks.SAND.defaultBlockState();
 try(var out=new PrintWriter(a[0])){
 for(int mode=0;mode<3;mode++)for(int seed:new int[]{0,17,2641}){
 for(int dx=-2;dx<=2;dx++)for(int dy=-2;dy<=3;dy++)for(int dz=-2;dz<=2;dz++)w.setBlock(p.offset(dx,dy,dz),air,2|16|32);
 w.setBlock(p.below(),sand,2|16|32);w.setBlock(p,Blocks.SHORT_DRY_GRASS.defaultBlockState(),2|16|32);
 var roof=mode==0?air:mode==1?Blocks.STONE.defaultBlockState():Blocks.GLASS.defaultBlockState();
 w.setBlock(p.above(),roof,2|16|32);
 for(var d:Direction.Plane.HORIZONTAL){var pos=p.relative(d);w.setBlock(pos.below(),d==Direction.EAST?sand:Blocks.STONE.defaultBlockState(),2|16|32);}
 w.getRandom().setSeed(seed);var meal=new ItemStack(Items.BONE_MEAL,5);
 for(int click=0;click<3;click++){
 int old=Block.getId(w.getBlockState(p)),up=Block.getId(w.getBlockState(p.above())),count=meal.getCount();long rng=peek(w.getRandom());
 boolean ok=BoneMealItem.growCrop(meal,w,p);
 out.printf("R\t%d\t%d\t%d\t%d\t%d\t%d\t%b\t%d\t%d\t%d\t%d\t%d\t%d%n",mode,seed,click,old,up,count,ok,Block.getId(w.getBlockState(p)),Block.getId(w.getBlockState(p.above())),meal.getCount(),rng,peek(w.getRandom()),Block.getId(w.getBlockState(p.east())));
 }
 }
 }
 System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}