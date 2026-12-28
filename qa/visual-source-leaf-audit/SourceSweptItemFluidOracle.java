import java.io.*;import java.nio.file.*;import java.util.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.level.block.state.properties.BlockStateProperties;import net.minecraft.world.entity.*;import net.minecraft.world.entity.item.*;import net.minecraft.world.item.*;import net.minecraft.world.phys.Vec3;import net.minecraft.core.*;import net.minecraft.tags.FluidTags;import net.minecraft.util.RandomSource;import net.minecraft.world.level.gameevent.GameEvent;import net.minecraft.util.ProblemReporter;
public class SourceSweptItemFluidOracle {
 static PrintWriter out;static java.lang.reflect.Field hp,rng;
 static String v(Vec3 v){return String.format(Locale.ROOT,"%.12f\t%.12f\t%.12f",v.x,v.y,v.z);}
 static int hp(ItemEntity e){try{return hp.getInt(e);}catch(Exception x){throw new RuntimeException(x);}}
 static void raw(ServerLevel w,BlockPos p,BlockState s){w.getChunk(p.getX()>>4,p.getZ()>>4).getSection(w.getSectionIndex(p.getY())).setBlockState(p.getX()&15,p.getY()&15,p.getZ()&15,s);}
 static class Probe extends ItemEntity {
  int c=-1,t=0;
  Probe(ServerLevel w,double x,double y,double vx){super(w,x,y,8.5,new ItemStack(Items.DIRT),vx,0,0);}
  void e(String tag){if(c>=0)out.printf("E\t%d\t%d\t%s\t%d\t%d\t%b\t%s\t%s%n",c,t,tag,hp(this),getRemainingFireTicks(),isRemoved(),v(position()),v(getDeltaMovement()));}
  @Override public void lavaHurt(){e("lava_before");super.lavaHurt();e("lava_after");}
  @Override public void igniteForTicks(int n){e("ignite_before_"+n);super.igniteForTicks(n);e("ignite_after_"+n);}
  @Override public void clearFire(){e("clear_before");super.clearFire();e("clear_after");}
  @Override public void gameEvent(Holder<GameEvent> ev,Entity from){if(ev.is(GameEvent.ENTITY_DAMAGE))e("damage");super.gameEvent(ev,from);}
  @Override public void move(MoverType type,Vec3 mv){if(c>=0)out.printf("M\t%d\t%d\t%s\t%s%n",c,t,v(position()),v(mv));super.move(type,mv);e("move_after");}
 }
 static void row(Probe p,int t){out.printf(Locale.ROOT,"T\t%d\t%d\t%d\t%d\t%s\t%s\t%d\t%d\t%b\t%b\t%b\t%b\t%b\t%.12f\t%.12f\t%d%n",p.c,t,p.tickCount,Math.floorMod(p.tickCount+p.getId(),4),v(p.position()),v(p.getDeltaMovement()),hp(p),p.getRemainingFireTicks(),p.isRemoved(),p.onGround(),p.noPhysics,p.isInWater(),p.isInLava(),p.getFluidHeight(FluidTags.WATER),p.getFluidHeight(FluidTags.LAVA),p.getAge());}
 public static void main(String[]a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-swept-item-fluid");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);
 hp=ItemEntity.class.getDeclaredField("health");hp.setAccessible(true);rng=Entity.class.getDeclaredField("random");rng.setAccessible(true);
 try(var writer=new PrintWriter(a[0])){out=writer;int c=0;
 for(int scene=0;scene<=7;scene++)for(int sample=0;sample<4;sample++){
  for(int x=3;x<=14;x++)for(int z=6;z<=10;z++)for(int y=159;y<=163;y++)raw(w,new BlockPos(x,y,z),y==159?Blocks.STONE.defaultBlockState():Blocks.AIR.defaultBlockState());
  var lava=Blocks.LAVA.defaultBlockState().setValue(BlockStateProperties.LEVEL,7);var water=Blocks.WATER.defaultBlockState().setValue(BlockStateProperties.LEVEL,7);
  if(scene<=5)raw(w,new BlockPos(8,160,8),lava);
  if(scene==2)raw(w,new BlockPos(10,160,8),water);
  if(scene==3)raw(w,new BlockPos(10,160,8),lava);
  if(scene==4)raw(w,new BlockPos(9,160,8),lava);
  if(scene==6)raw(w,new BlockPos(8,160,8),Blocks.OAK_SLAB.defaultBlockState().setValue(BlockStateProperties.WATERLOGGED,true));
  if(scene==7)raw(w,new BlockPos(8,160,8),water);
  double x=sample%2==0?7.5:11.5, vx=sample%2==0?4:-4, y=160.02;
  if(scene==0){x=sample%2==0?7.5:9.5;vx=sample%2==0?2:-2;}
  if(scene==1){x=sample%2==0?7.5:9.5;vx=sample%2==0?2:-2;y=160.2;}
  if(scene>=5){x=8.5;vx=0;y=scene==6?160.7:160.02;}
  boolean ground=scene>=5;boolean burning=(scene==2||scene==6||scene==7)&&sample>=2;
  var p=new Probe(w,x,y,vx);p.c=c;p.setId(10000+sample);p.setNoGravity(!ground);p.setOnGround(ground);p.setDefaultPickUpDelay();((RandomSource)rng.get(p)).setSeed(2641);
  if(burning)p.setRemainingFireTicks(65); if((scene==0||scene==3||scene==4)&&sample>=2)hp.setInt(p,30);
  out.printf(Locale.ROOT,"C\t%d\t%d\t%d\t%.12f\t%.12f\t%.12f\t%b\t%d\t%d\t%d%n",c,scene,sample,x,y,vx,ground,hp(p),p.getRemainingFireTicks(),p.getId());
  row(p,0);
  for(int t=1;t<=8&&!p.isRemoved();t++){p.t=t;w.tickNonPassenger(p);row(p,t);if(t==1||t==5){var val=TagValueOutput.createWithContext(ProblemReporter.DISCARDING,w.registryAccess());p.saveWithoutId(val);var tag=val.buildResult();out.printf("N\t%d\t%d\t%s\t%s\t%s\t%s%n",c,t,tag.get("Fire"),tag.get("Health"),tag.get("Age"),tag.get("PickupDelay"));}}
  out.printf("R\t%d\t%d%n",c,((RandomSource)rng.get(p)).nextLong());c++;
 }out.printf("END\t%d%n",c);}System.exit(0);
 }catch(Throwable x){x.printStackTrace();System.exit(1);}}
}
