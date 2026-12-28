import java.io.*;import java.util.*;import java.nio.file.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.server.network.*;import net.minecraft.network.protocol.Packet;import io.netty.channel.ChannelFutureListener;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.gamerules.GameRules;import net.minecraft.world.entity.*;import net.minecraft.world.phys.*;import net.minecraft.world.damagesource.DamageSource;import net.minecraft.core.*;import com.mojang.authlib.GameProfile;import sun.misc.Unsafe;
public class SourceServerPlayerCactusMoveOracle{
 static class Sink extends ServerGamePacketListenerImpl {Sink(){super(null,null,null,null);}@Override public void send(Packet<?> p){}@Override public void send(Packet<?>p,ChannelFutureListener f){}@Override public void tickClientLoadTimeout(){}@Override public void markClientUnloadedAfterDeath(){}}
 static class Probe extends ServerPlayer {int calls=0,accepted=0;String last="none";float amount;Probe(GameTestServer s,ServerLevel w,int c){super(s,w,new GameProfile(UUID.nameUUIDFromBytes(("source-cactus-"+c).getBytes()),"NativeQA"),ClientInformation.createDefault());}
 @Override public boolean hurtServer(ServerLevel w,DamageSource d,float a){calls++;last=d.getMsgId();amount=a;boolean b=super.hurtServer(w,d,a);if(b)accepted++;return b;}}
 static String vec(Vec3 v){return String.format(Locale.ROOT,"%.12f\t%.12f\t%.12f",v.x,v.y,v.z);}
 public static void main(String[]a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(Unsafe)uf.get(null);var setmode=ServerPlayerGameMode.class.getDeclaredMethod("setGameModeForPlayer",GameType.class,GameType.class);setmode.setAccessible(true);
 var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-server-player-cactus-move");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getGameRules().set(GameRules.NATURAL_HEALTH_REGENERATION,false,srv);w.getGameRules().set(GameRules.SHOW_DEATH_MESSAGES,false,srv);w.getGameRules().set(GameRules.KEEP_INVENTORY,true,srv);
 for(int x=5;x<=14;x++)for(int z=5;z<=11;z++){w.setBlock(new BlockPos(x,110,z),Blocks.SAND.defaultBlockState(),2|16|32);for(int y=111;y<=115;y++)w.setBlock(new BlockPos(x,y,z),Blocks.AIR.defaultBlockState(),2|16|32);}
 var ex=net.minecraft.world.food.FoodData.class.getDeclaredField("exhaustionLevel");ex.setAccessible(true);
 var target=new BlockPos(8,111,8);int cid=0;
 try(var out=new PrintWriter(a[0])){for(int type=0;type<2;type++)for(int scene=0;scene<4;scene++){
 var state=type==0?Blocks.CACTUS.defaultBlockState():Blocks.CACTUS_FLOWER.defaultBlockState();w.setBlock(target,state,2|16|32);if(!state.canSurvive(w,target))throw new AssertionError("unsupported source fixture");
 var p=new Probe(srv,w,cid);p.connection=(Sink)u.allocateInstance(Sink.class);setmode.invoke(p.gameMode,GameType.SURVIVAL,GameType.SURVIVAL);p.setHealth(20);p.setNoGravity(true);p.setDeltaMovement(Vec3.ZERO);p.setOnGround(true);
 double z=scene==0?8.5:scene==1?7.65:scene==2?7.72:8.5;p.setPos(scene==3?7.7625:7.10,111,z);out.printf("C\t%d\t%d\t%d\t%d\t%s\t%.9g%n",cid,type,scene,Block.getId(state),state,p.getBbWidth());
 for(int t=0;t<=42;t++){
 out.printf(Locale.ROOT,"T\t%d\t%d\t%s\t%s\t%.9g\t%d\t%d\t%d\t%.9g\t%.9g\t%d\t%d\t%s\t%.9g\t%b\t%b%n",cid,t,vec(p.position()),vec(p.getDeltaMovement()),p.getHealth(),p.damageCooldownTime,p.hurtTime,p.hurtDuration,p.getHurtDir(),ex.getFloat(p.getFoodData()),p.calls,p.accepted,p.last,p.amount,p.onGround(),p.horizontalCollision);
 if(t==42)break;p.tickCount++;p.tick();var old=p.position();p.move(MoverType.SELF,new Vec3(scene==3?0:.12,0,0));var mv=p.position().subtract(old);out.printf(Locale.ROOT,"P\t%d\t%d\t%s\t%s\t%b\t%b%n",cid,t+1,vec(p.position()),vec(mv),p.horizontalCollision,p.verticalCollision);p.setOnGroundWithMovement(true,mv);p.updateFallDistanceAndCheckFallDamageForClientControlledEntity(mv,true);p.doTick();
 }cid++;}
 }
 System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}