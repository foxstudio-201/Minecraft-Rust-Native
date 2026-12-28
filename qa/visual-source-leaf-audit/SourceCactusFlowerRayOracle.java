import java.io.*;import java.nio.file.*;import java.util.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.server.network.*;import net.minecraft.network.protocol.Packet;import io.netty.channel.ChannelFutureListener;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.entity.*;import net.minecraft.world.item.*;import net.minecraft.world.item.context.BlockPlaceContext;import net.minecraft.world.InteractionHand;import net.minecraft.world.phys.*;import net.minecraft.world.phys.shapes.CollisionContext;import net.minecraft.world.ticks.*;import net.minecraft.core.*;import net.minecraft.util.RandomSource;import net.minecraft.world.level.levelgen.LegacyRandomSource;import java.util.concurrent.atomic.AtomicLong;import com.mojang.authlib.GameProfile;import sun.misc.Unsafe;
public class SourceCactusFlowerRayOracle{
 static class Sink extends ServerGamePacketListenerImpl {Sink(){super(null,null,null,null);}@Override public void send(Packet<?> p){}@Override public void send(Packet<?> p,ChannelFutureListener f){}}
 static long peek(RandomSource r)throws Exception{var f=LegacyRandomSource.class.getDeclaredField("seed");f.setAccessible(true);var c=new LegacyRandomSource(0);((AtomicLong)f.get(c)).set(((AtomicLong)f.get(r)).get());return c.nextLong();}
 public static void main(String[]a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(Unsafe)uf.get(null);var setmode=ServerPlayerGameMode.class.getDeclaredMethod("setGameModeForPlayer",GameType.class,GameType.class);setmode.setAccessible(true);
 var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-cactus-flower-ray");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);var p=new BlockPos(15,112,8);var target=p.east();var red=Blocks.REDSTONE_BLOCK.defaultBlockState();var ticks=w.getBlockTicks();var area=new net.minecraft.world.level.levelgen.structure.BoundingBox(10,105,3,20,120,13);
 var player=new ServerPlayer(srv,w,new GameProfile(new UUID(0,4242),"NativeQA"),ClientInformation.createDefault());player.connection=(Sink)u.allocateInstance(Sink.class);setmode.invoke(player.gameMode,GameType.SURVIVAL,GameType.SURVIVAL);player.setPos(target.getX()+.5,target.getY()+2.1,target.getZ()+.5);w.getEntityManager().updateChunkStatus(new ChunkPos(0,0),FullChunkStatus.ENTITY_TICKING);w.getEntityManager().updateChunkStatus(new ChunkPos(1,0),FullChunkStatus.ENTITY_TICKING);w.addNewPlayer(player);
 for(int dx=-3;dx<=3;dx++)for(int dy=-2;dy<=4;dy++)for(int dz=-3;dz<=3;dz++)w.setBlock(target.offset(dx,dy,dz),Blocks.AIR.defaultBlockState(),2|16|32);
 w.setBlock(target.below(2),Blocks.SAND.defaultBlockState(),2|16|32);
 w.setBlock(target.below(),Blocks.CACTUS.defaultBlockState(),2|16|32);
 w.setBlock(target,Blocks.CACTUS_FLOWER.defaultBlockState(),2|16|32);
 if(!w.getBlockState(target).canSurvive(w,target))throw new AssertionError("invalid supported flower");
 double[][] v={{.5,.5},{.5,.0635},{.5,.0615},{.5,.9365},{.5,.9385},{.749,.5},{.751,.5},{-.5,.5}};
 try(var out=new PrintWriter(a[0])){
 for(int axis=0;axis<2;axis++)for(int dir=0;dir<2;dir++)for(int i=0;i<v.length;i++)for(var kind:new ClipContext.Block[]{ClipContext.Block.OUTLINE,ClipContext.Block.COLLIDER}){
 double y=target.getY()+v[i][0], lateral=v[i][1];double a0=dir==0?-2:3,a1=dir==0?3:-2;
 Vec3 from=axis==0?new Vec3(target.getX()+a0,y,target.getZ()+lateral):new Vec3(target.getX()+lateral,y,target.getZ()+a0);
 Vec3 to=axis==0?new Vec3(target.getX()+a1,y,target.getZ()+lateral):new Vec3(target.getX()+lateral,y,target.getZ()+a1);
 var h=w.clip(new ClipContext(from,to,kind,ClipContext.Fluid.NONE,player));var hp=h.getBlockPos();var hv=h.getLocation();
 out.printf("C\t%d\t%d\t%d\t%s\t%.9f\t%.9f\t%.9f\t%.9f\t%.9f\t%.9f\t%s\t%d\t%d\t%d\t%d\t%s\t%.9f\t%.9f\t%.9f%n",axis,dir,i,kind,from.x,from.y,from.z,to.x,to.y,to.z,h.getType(),hp.getX(),hp.getY(),hp.getZ(),h.getType()==HitResult.Type.BLOCK?Block.getId(w.getBlockState(hp)):0,h.getDirection(),hv.x,hv.y,hv.z);
 }
 }
 System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}