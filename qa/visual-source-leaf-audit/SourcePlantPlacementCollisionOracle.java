import java.io.*;import java.nio.file.*;import java.util.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.server.network.*;import net.minecraft.network.protocol.Packet;import io.netty.channel.ChannelFutureListener;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.entity.*;import net.minecraft.world.item.*;import net.minecraft.world.item.context.BlockPlaceContext;import net.minecraft.world.InteractionHand;import net.minecraft.world.phys.*;import net.minecraft.world.phys.shapes.CollisionContext;import net.minecraft.world.ticks.*;import net.minecraft.core.*;import net.minecraft.util.RandomSource;import net.minecraft.world.level.levelgen.LegacyRandomSource;import java.util.concurrent.atomic.AtomicLong;import com.mojang.authlib.GameProfile;import sun.misc.Unsafe;
public class SourcePlantPlacementCollisionOracle{
 static class Sink extends ServerGamePacketListenerImpl {Sink(){super(null,null,null,null);}@Override public void send(Packet<?> p){}@Override public void send(Packet<?> p,ChannelFutureListener f){}}
 static long peek(RandomSource r)throws Exception{var f=LegacyRandomSource.class.getDeclaredField("seed");f.setAccessible(true);var c=new LegacyRandomSource(0);((AtomicLong)f.get(c)).set(((AtomicLong)f.get(r)).get());return c.nextLong();}
 public static void main(String[]a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(Unsafe)uf.get(null);var setmode=ServerPlayerGameMode.class.getDeclaredMethod("setGameModeForPlayer",GameType.class,GameType.class);setmode.setAccessible(true);
 var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-plant-placement-collision");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);var p=new BlockPos(15,112,8);var target=p.east();var red=Blocks.REDSTONE_BLOCK.defaultBlockState();var ticks=w.getBlockTicks();var area=new net.minecraft.world.level.levelgen.structure.BoundingBox(10,105,3,20,120,13);
 var player=new ServerPlayer(srv,w,new GameProfile(new UUID(0,4242),"NativeQA"),ClientInformation.createDefault());player.connection=(Sink)u.allocateInstance(Sink.class);setmode.invoke(player.gameMode,GameType.SURVIVAL,GameType.SURVIVAL);player.setPos(target.getX()+.5,target.getY()+2.1,target.getZ()+.5);w.getEntityManager().updateChunkStatus(new ChunkPos(0,0),FullChunkStatus.ENTITY_TICKING);w.getEntityManager().updateChunkStatus(new ChunkPos(1,0),FullChunkStatus.ENTITY_TICKING);w.addNewPlayer(player);
 try(var out=new PrintWriter(a[0])){
 for(int mode=0;mode<5;mode++)for(int control=0;control<3;control++){
 for(int dx=-2;dx<=2;dx++)for(int dy=-2;dy<=4;dy++)for(int dz=-2;dz<=2;dz++)w.setBlock(p.offset(dx,dy,dz),Blocks.AIR.defaultBlockState(),2|16|32);
 var base=mode==4?Blocks.SAND:Blocks.CLAY;
 w.setBlock(target.below(),base.defaultBlockState(),2|16|32);
 if(mode==1)w.setBlock(target.below(),Blocks.BIG_DRIPLEAF.defaultBlockState(),2|16|32);
 if(mode==1)w.setBlock(target.below(2),Blocks.CLAY.defaultBlockState(),2|16|32);
 if(mode==3)w.setBlock(target,Blocks.WATER.defaultBlockState(),2|16|32);
 ticks.clearArea(area);
 var item=mode<=1?Items.BIG_DRIPLEAF:mode<=3?Items.SMALL_DRIPLEAF:Items.CACTUS;
 var block=mode<=1?Blocks.BIG_DRIPLEAF:mode<=3?Blocks.SMALL_DRIPLEAF:Blocks.CACTUS;
 double px=target.getX()+(control==2?-.27:.5),py=target.getY()+(control==0?.35:control==1?1.1:0),pz=target.getZ()+.5;
 if(mode==4&&control==1)py=target.getY()+1.1;
 player.setPos(px,py,pz);
 var stack=new ItemStack(item,2);player.setItemInHand(InteractionHand.MAIN_HAND,stack);
 var hit=new BlockHitResult(new Vec3(target.getX()+.5,target.getY(),target.getZ()+.5),Direction.UP,target.below(),false);var ctx=new BlockPlaceContext(player,InteractionHand.MAIN_HAND,stack,hit);
 if(!ctx.getClickedPos().equals(target))throw new AssertionError("wrong context "+mode+" "+ctx.getClickedPos());
 var before=w.getBlockState(target);var under=w.getBlockState(target.below());var upper=w.getBlockState(target.above());
 w.getRandom().setSeed(2641);long rng=peek(w.getRandom());
 var placed=block.getStateForPlacement(ctx);boolean unob=placed!=null&&w.isUnobstructed(placed,target,CollisionContext.placementContext(player));
 var result=((BlockItem)item).place(ctx);
 out.printf("C\t%d\t%d\t%.4f\t%.4f\t%.4f\t%s\t%b\t%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d%n",mode,control,px,py,pz,placed,unob,result,stack.getCount(),Block.getId(before),Block.getId(w.getBlockState(target)),Block.getId(under),Block.getId(w.getBlockState(target.below())),Block.getId(upper),Block.getId(w.getBlockState(target.above())),rng,peek(w.getRandom()));
 out.flush();
 }}
 System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}