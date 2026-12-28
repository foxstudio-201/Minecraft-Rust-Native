import java.io.*;import java.nio.file.*;import java.util.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.server.network.*;import net.minecraft.network.protocol.Packet;import io.netty.channel.ChannelFutureListener;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.entity.*;import net.minecraft.world.item.*;import net.minecraft.world.item.context.BlockPlaceContext;import net.minecraft.world.InteractionHand;import net.minecraft.world.phys.*;import net.minecraft.world.phys.shapes.CollisionContext;import net.minecraft.world.ticks.*;import net.minecraft.core.*;import net.minecraft.util.RandomSource;import net.minecraft.world.level.levelgen.LegacyRandomSource;import java.util.concurrent.atomic.AtomicLong;import com.mojang.authlib.GameProfile;import sun.misc.Unsafe;
public class SourceDryVegetationMealDropOracle{
 static class Sink extends ServerGamePacketListenerImpl {Sink(){super(null,null,null,null);}@Override public void send(Packet<?> p){}@Override public void send(Packet<?> p,ChannelFutureListener f){}}
 static long peek(RandomSource r)throws Exception{var f=LegacyRandomSource.class.getDeclaredField("seed");f.setAccessible(true);var c=new LegacyRandomSource(0);((AtomicLong)f.get(c)).set(((AtomicLong)f.get(r)).get());return c.nextLong();}
 public static void main(String[]a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(Unsafe)uf.get(null);var setmode=ServerPlayerGameMode.class.getDeclaredMethod("setGameModeForPlayer",GameType.class,GameType.class);setmode.setAccessible(true);
 var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-dry-vegetation-meal-drop");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);var p=new BlockPos(15,112,8);var target=p.east();var red=Blocks.REDSTONE_BLOCK.defaultBlockState();var ticks=w.getBlockTicks();var area=new net.minecraft.world.level.levelgen.structure.BoundingBox(10,105,3,20,120,13);
 var player=new ServerPlayer(srv,w,new GameProfile(new UUID(0,4242),"NativeQA"),ClientInformation.createDefault());player.connection=(Sink)u.allocateInstance(Sink.class);var cs=ServerGamePacketListenerImpl.class.getDeclaredField("chunkSender");cs.setAccessible(true);cs.set(player.connection,new PlayerChunkSender(false));var pf=ServerGamePacketListenerImpl.class.getDeclaredField("player");pf.setAccessible(true);pf.set(player.connection,player);setmode.invoke(player.gameMode,GameType.SURVIVAL,GameType.SURVIVAL);player.setPos(target.getX()+.5,target.getY()+2.1,target.getZ()+.5);w.getEntityManager().updateChunkStatus(new ChunkPos(0,0),FullChunkStatus.ENTITY_TICKING);w.getEntityManager().updateChunkStatus(new ChunkPos(1,0),FullChunkStatus.ENTITY_TICKING);w.addNewPlayer(player);
 var air=Blocks.AIR.defaultBlockState();var sand=Blocks.SAND.defaultBlockState();
 var ds=new Direction[]{Direction.NORTH,Direction.EAST,Direction.SOUTH,Direction.WEST};
 try(var out=new PrintWriter(a[0])){
 for(int scene=0;scene<5;scene++)for(int seed:new int[]{0,17,2641}){
 for(int dx=-2;dx<=2;dx++)for(int dy=-2;dy<=2;dy++)for(int dz=-2;dz<=2;dz++)w.setBlock(p.offset(dx,dy,dz),air,2|16|32);
 w.setBlock(p.below(),sand,2|16|32);w.setBlock(p,Blocks.SHORT_DRY_GRASS.defaultBlockState(),2|16|32);
 for(int i=0;i<4;i++){var q=p.relative(ds[i]);w.setBlock(q.below(),scene==1?Blocks.STONE.defaultBlockState():sand,2|16|32);
 if(scene==2||scene==3&&i!=1||scene==4&&i==0)w.setBlock(q,Blocks.STONE.defaultBlockState(),2|16|32);}
 w.getRandom().setSeed(seed);var meal=new ItemStack(Items.BONE_MEAL,12);
 for(int n=0;n<7;n++){long pre=peek(w.getRandom());int old=Block.getId(w.getBlockState(p));boolean ok=BoneMealItem.growCrop(meal,w,p);long post=peek(w.getRandom());
 out.printf("G\t%d\t%d\t%d\t%d\t%b\t%d\t%d\t%d\t%d",scene,seed,n,old,ok,meal.getCount(),Block.getId(w.getBlockState(p)),pre,post);for(var d:ds)out.printf("\t%d",Block.getId(w.getBlockState(p.relative(d))));out.println();}
 }
 // Proper world RNG positions and independent loot sequence. Reset keyed sequence independently per scene.
 var seq=net.minecraft.resources.Identifier.parse("minecraft:blocks/dead_bush");var areaBox=new AABB(p).inflate(4);
 for(int scene=0;scene<4;scene++)for(int seed:new int[]{0,17,2641,3901}){
 for(var e:w.getEntitiesOfClass(net.minecraft.world.entity.item.ItemEntity.class,areaBox))e.discard();
 w.setBlock(p.below(),sand,2|16|32);w.setBlock(p,Blocks.DEAD_BUSH.defaultBlockState(),2|16|32);
 w.getRandom().setSeed(seed);srv.getRandomSequences().reset(seq,seed);long pre=peek(w.getRandom());
 if(scene==0)w.setBlockAndUpdate(p.below(),air);
 if(scene==1)w.setBlockAndUpdate(p.below(),Blocks.STONE.defaultBlockState());
 if(scene>=2){player.setPos(p.getX()-2.5,p.getY()-1.12,p.getZ()+.5);player.setOnGround(true);player.setItemInHand(InteractionHand.MAIN_HAND,new ItemStack(scene==2?Items.AIR:Items.SHEARS));if(!player.gameMode.destroyBlock(p))throw new AssertionError("actual destroy rejected");}
 var drops=w.getEntitiesOfClass(net.minecraft.world.entity.item.ItemEntity.class,areaBox);long post=peek(w.getRandom());long serializedLootNext=srv.getRandomSequences().get(seq,seed).nextLong();
 out.printf("D\t%d\t%d\t%d\t%d\t%d\t%d\t%d%n",scene,seed,Block.getId(w.getBlockState(p)),drops.size(),pre,post,serializedLootNext);
 for(var e:drops){out.printf(Locale.ROOT,"I\t%d\t%d\t%s\t%d\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g%n",scene,seed,net.minecraft.core.registries.BuiltInRegistries.ITEM.getKey(e.getItem().getItem()),e.getItem().getCount(),e.getX(),e.getY(),e.getZ(),e.getDeltaMovement().x,e.getDeltaMovement().y,e.getDeltaMovement().z);}
 }
 }
 System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}