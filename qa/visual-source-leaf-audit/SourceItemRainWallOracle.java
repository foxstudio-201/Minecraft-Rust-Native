import java.io.*;import java.nio.file.*;import java.util.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.level.block.state.properties.BlockStateProperties;import net.minecraft.world.level.biome.*;import net.minecraft.world.level.levelgen.Heightmap;import net.minecraft.world.entity.*;import net.minecraft.world.entity.item.*;import net.minecraft.world.item.*;import net.minecraft.world.phys.Vec3;import net.minecraft.core.*;import net.minecraft.core.registries.Registries;import net.minecraft.tags.FluidTags;import net.minecraft.util.RandomSource;
public class SourceItemRainWallOracle{
 static PrintWriter out;static java.lang.reflect.Field hp,rng,cooldown;
 static int get(java.lang.reflect.Field f,Object p){try{return f.getInt(p);}catch(Exception e){throw new RuntimeException(e);}}
 static String v(Vec3 v){return String.format(Locale.ROOT,"%.12f\t%.12f\t%.12f",v.x,v.y,v.z);}
 static void raw(ServerLevel w,BlockPos p,BlockState s){w.getChunk(p.getX()>>4,p.getZ()>>4).getSection(w.getSectionIndex(p.getY())).setBlockState(p.getX()&15,p.getY()&15,p.getZ()&15,s);}
 static class Probe extends ItemEntity{
  int c=-1,t=0;
  Probe(ServerLevel w,double x,double y,double vx){super(w,x,y,8.5,new ItemStack(Items.DIRT),vx,0,0);}
  void e(String tag){if(c>=0)out.printf("E\t%d\t%d\t%s\t%d\t%d\t%d\t%b\t%s\t%s%n",c,t,tag,SourceItemRainWallOracle.get(hp,this),getRemainingFireTicks(),SourceItemRainWallOracle.get(cooldown,this),isRemoved(),v(position()),v(getDeltaMovement()));}
  @Override public void lavaHurt(){e("lava_before");super.lavaHurt();e("lava_after");}
  @Override public void clearFire(){e("clear_before");super.clearFire();e("clear_after");}
  @Override protected void playEntityOnFireExtinguishedSound(){e("fizz_before");super.playEntityOnFireExtinguishedSound();e("fizz_after");}
  @Override public void move(MoverType m,Vec3 mv){out.printf("M\t%d\t%d\t%s\t%s%n",c,t,v(position()),v(mv));super.move(m,mv);e("move_after");}
 }
 static void row(Probe p,int t,ServerLevel w)throws Exception{
  var feet=p.blockPosition();var head=BlockPos.containing(feet.getX(),p.getBoundingBox().maxY,feet.getZ());
  out.printf(Locale.ROOT,"T\t%d\t%d\t%d\t%d\t%s\t%s\t%d\t%d\t%d\t%b\t%b\t%b\t%b\t%b\t%b\t%b\t%b\t%b\t%d\t%d\t%s\t%s\t%d%n",p.c,t,p.tickCount,Math.floorMod(p.tickCount+p.getId(),4),v(p.position()),v(p.getDeltaMovement()),get(hp,p),p.getRemainingFireTicks(),get(cooldown,p),p.isRemoved(),p.onGround(),p.noPhysics,p.isInWater(),p.isInLava(),p.displayFireAnimation(),w.isRaining(),w.isRainingAt(feet),w.isRainingAt(head),w.getHeightmapPos(Heightmap.Types.MOTION_BLOCKING,feet).getY(),w.getHeightmapPos(Heightmap.Types.MOTION_BLOCKING,head).getY(),w.precipitationAt(feet),w.precipitationAt(head),p.getAge());
 }
 public static void main(String[] a)throws Exception{Locale.setDefault(Locale.ROOT);SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-item-rain-wall");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();var chunk=w.getChunk(0,0);var biomes=w.registryAccess().lookupOrThrow(Registries.BIOME);
 hp=ItemEntity.class.getDeclaredField("health");hp.setAccessible(true);rng=Entity.class.getDeclaredField("random");rng.setAccessible(true);cooldown=Entity.class.getDeclaredField("extinguishSoundCooldown");cooldown.setAccessible(true);
 try(var wr=new PrintWriter(a[0])){out=wr;int c=0;for(int scene=0;scene<8;scene++)for(int sample=0;sample<4;sample++){
  var holder=biomes.getOrThrow(scene==2?Biomes.SNOWY_PLAINS:scene==3?Biomes.DESERT:Biomes.PLAINS);for(int sy=9;sy<=11;sy++)chunk.getSection(chunk.getSectionIndexFromSectionY(sy)).fillBiome((x,y,z)->holder,0,sy*4,0);
  for(int x=3;x<=14;x++)for(int z=6;z<=10;z++)for(int y=158;y<w.getMaxY();y++)raw(w,new BlockPos(x,y,z),y==158||(y==159&&scene!=4)||(scene==1&&y==163)?Blocks.STONE.defaultBlockState():Blocks.AIR.defaultBlockState());
  if(scene==4)raw(w,new BlockPos(8,159,8),Blocks.OAK_SLAB.defaultBlockState());
  if(scene>=6){raw(w,new BlockPos(9,160,8),Blocks.LAVA.defaultBlockState().setValue(BlockStateProperties.LEVEL,7));if(scene==6)raw(w,new BlockPos(8,160,8),Blocks.STONE.defaultBlockState());}
  Heightmap.primeHeightmaps(chunk,EnumSet.of(Heightmap.Types.MOTION_BLOCKING));w.setRainLevel(scene<=4?1f:0f);
  boolean wall=scene>=6;double x=wall?7.5:8.5,y=wall?160.02:scene==4?159.8:160;double vx=wall?3:0;
  var p=new Probe(w,x,y,vx);p.c=c;p.setId(20000+c);p.setNoGravity(!wall);p.setOnGround(!wall);p.setDefaultPickUpDelay();p.setRemainingFireTicks(wall?0:sample>=2?299:300);((RandomSource)rng.get(p)).setSeed(2641);hp.setInt(p,wall?5:30);
  if(!w.addFreshEntity(p))throw new AssertionError("registration failed "+c);
  out.printf(Locale.ROOT,"C\t%d\t%d\t%d\t%.12f\t%.12f\t%.12f\t%d\t%d\t%d\t%b%n",c,scene,sample,x,y,vx,p.getId(),get(hp,p),p.getRemainingFireTicks(),w.getEntity(p.getId())==p);
  row(p,0,w);for(int t=1;t<=12&&!p.isRemoved();t++){p.t=t;w.tickNonPassenger(p);row(p,t,w);}
  out.printf("R\t%d\t%d%n",c,((RandomSource)rng.get(p)).nextLong());p.discard();c++;
 }out.printf("END\t%d%n",c);}System.exit(0);}
}

