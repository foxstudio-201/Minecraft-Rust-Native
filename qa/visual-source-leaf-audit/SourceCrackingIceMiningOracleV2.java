import java.io.*;import java.nio.file.*;import java.util.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.server.network.*;import net.minecraft.network.protocol.Packet;import io.netty.channel.ChannelFutureListener;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.entity.*;import net.minecraft.world.item.*;import net.minecraft.world.item.context.BlockPlaceContext;import net.minecraft.world.InteractionHand;import net.minecraft.world.phys.*;import net.minecraft.world.phys.shapes.CollisionContext;import net.minecraft.world.ticks.*;import net.minecraft.core.*;import net.minecraft.util.RandomSource;import net.minecraft.world.level.levelgen.LegacyRandomSource;import java.util.concurrent.atomic.AtomicLong;import com.mojang.authlib.GameProfile;import sun.misc.Unsafe;
public class SourceCrackingIceMiningOracleV2{
 static class Sink extends ServerGamePacketListenerImpl {Sink(){super(null,null,null,null);}@Override public void send(Packet<?> p){}@Override public void send(Packet<?> p,ChannelFutureListener f){}}
 static long peek(RandomSource r)throws Exception{var f=LegacyRandomSource.class.getDeclaredField("seed");f.setAccessible(true);var c=new LegacyRandomSource(0);((AtomicLong)f.get(c)).set(((AtomicLong)f.get(r)).get());return c.nextLong();}
 public static void main(String[]a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(Unsafe)uf.get(null);var setmode=ServerPlayerGameMode.class.getDeclaredMethod("setGameModeForPlayer",GameType.class,GameType.class);setmode.setAccessible(true);
 var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-cracking-ice-mining-v2");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);var p=new BlockPos(15,112,8);var target=p.east();var red=Blocks.REDSTONE_BLOCK.defaultBlockState();var ticks=w.getBlockTicks();var area=new net.minecraft.world.level.levelgen.structure.BoundingBox(10,105,3,20,120,13);
 var player=new ServerPlayer(srv,w,new GameProfile(new UUID(0,4242),"NativeQA"),ClientInformation.createDefault());player.connection=(Sink)u.allocateInstance(Sink.class);var cs=ServerGamePacketListenerImpl.class.getDeclaredField("chunkSender");cs.setAccessible(true);cs.set(player.connection,new PlayerChunkSender(false));var pf=ServerGamePacketListenerImpl.class.getDeclaredField("player");pf.setAccessible(true);pf.set(player.connection,player);setmode.invoke(player.gameMode,GameType.SURVIVAL,GameType.SURVIVAL);player.setPos(target.getX()+.5,target.getY()+2.1,target.getZ()+.5);w.getEntityManager().updateChunkStatus(new ChunkPos(0,0),FullChunkStatus.ENTITY_TICKING);w.getEntityManager().updateChunkStatus(new ChunkPos(1,0),FullChunkStatus.ENTITY_TICKING);w.addNewPlayer(player);
 var prop=CrackingIceBlock.AGE;var air=Blocks.AIR.defaultBlockState();
 var silk=w.registryAccess().lookupOrThrow(net.minecraft.core.registries.Registries.ENCHANTMENT).getOrThrow(net.minecraft.world.item.enchantment.Enchantments.SILK_TOUCH);
 var tools=new Item[]{Items.AIR,Items.WOODEN_PICKAXE,Items.STONE_PICKAXE,Items.IRON_PICKAXE,Items.SHEARS,Items.WOODEN_SHOVEL,Items.IRON_PICKAXE};
 try(var out=new PrintWriter(a[0])){
 for(int type=0;type<2;type++)for(int age=0;age<4;age++)for(int sup=0;sup<2;sup++)for(int tool=0;tool<tools.length;tool++){
 for(int dx=-1;dx<=1;dx++)for(int dy=-2;dy<=2;dy++)for(int dz=-1;dz<=1;dz++)w.setBlock(target.offset(dx,dy,dz),air,2|16|32);
 for(var e:w.getEntitiesOfClass(net.minecraft.world.entity.item.ItemEntity.class,new AABB(target).inflate(3)))e.discard();ticks.clearArea(area);w.getFluidTicks().clearArea(area);
 w.setBlock(target.below(),sup==0?Blocks.STONE.defaultBlockState():air,2|16|32);
 var block=type==0?Blocks.FROSTED_ICE:Blocks.BRITTLE_ICE;var st=block.defaultBlockState().setValue(prop,age);w.setBlock(target,st,2|16|32);
 var stack=new ItemStack(tools[tool]);if(tool==6)stack.enchant(silk,1);
 player.setPos(target.getX()-2.5,target.getY()-1.12,target.getZ()+.5);player.setOnGround(true);player.setItemInHand(InteractionHand.MAIN_HAND,stack);
 var gm=player.gameMode;set(gm,"gameTicks",0);set(gm,"delayedTickStart",1);set(gm,"delayedDestroyPos",target);set(gm,"hasDelayedDestroy",true);
 boolean gate=player.hasCorrectToolForDrops(st);float progress=st.getDestroyProgress(player,w,target);int t=0;
 while(w.getBlockState(target).is(block)&&t<2000){gm.tick();t++;}
 var drops=new TreeMap<String,Integer>();for(var e:w.getEntitiesOfClass(net.minecraft.world.entity.item.ItemEntity.class,new AABB(target).inflate(3)))drops.merge(net.minecraft.core.registries.BuiltInRegistries.ITEM.getKey(e.getItem().getItem()).toString(),e.getItem().getCount(),Integer::sum);
 out.printf(Locale.ROOT,"D\t%d\t%d\t%d\t%d\t%b\t%.9g\t%d\t%d\t%d\t%s%n",type,age,sup,tool,gate,progress,t,Block.getId(w.getBlockState(target)),stack.getDamageValue(),drops);
 out.flush();
 }
 }
 System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
 static void set(ServerPlayerGameMode mode,String name,Object value)throws Exception{var f=ServerPlayerGameMode.class.getDeclaredField(name);f.setAccessible(true);f.set(mode,value);}
}