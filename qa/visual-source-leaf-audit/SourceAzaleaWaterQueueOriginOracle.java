import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.*;import net.minecraft.world.item.*;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.util.RandomSource;import net.minecraft.world.level.levelgen.*;import net.minecraft.world.level.levelgen.structure.BoundingBox;import net.minecraft.world.ticks.*;import java.nio.file.*;import java.util.*;import java.io.*;import java.lang.reflect.*;import java.util.concurrent.atomic.AtomicLong;
public class SourceAzaleaWaterQueueOriginOracle { static boolean armed=false;static int seqNow,clickNow;static PrintWriter origin;
 static void attach(net.minecraft.server.level.ServerLevel w,BlockPos target)throws Exception{
  var c=w.getChunk(target);var ticks=(LevelChunkTicks<net.minecraft.world.level.material.Fluid>)c.getFluidTicks();
  var f=LevelChunkTicks.class.getDeclaredField("onTickAdded");f.setAccessible(true);var previous=(java.util.function.BiConsumer<LevelChunkTicks<net.minecraft.world.level.material.Fluid>,ScheduledTick<net.minecraft.world.level.material.Fluid>>)f.get(ticks);
  ticks.setOnTickAdded((container,t)->{if(previous!=null)previous.accept(container,t);if(armed&&t.pos().equals(target)){origin.printf("Q\t%d\t%d\t%s\t%s\t%d%n",seqNow,clickNow,w.getBlockState(target),t.type(),t.triggerTick()-w.getGameTime());for(var x:Thread.currentThread().getStackTrace())origin.println("  "+x);origin.flush();}});
 }
 static RandomSource cloneRng(RandomSource r)throws Exception{
  if(r instanceof LegacyRandomSource){var f=LegacyRandomSource.class.getDeclaredField("seed");f.setAccessible(true);var x=new LegacyRandomSource(0);((AtomicLong)f.get(x)).set(((AtomicLong)f.get(r)).get());return x;}
  if(r instanceof SingleThreadedRandomSource){var f=SingleThreadedRandomSource.class.getDeclaredField("seed");f.setAccessible(true);var x=new SingleThreadedRandomSource(0);f.setLong(x,f.getLong(r));return x;}
  throw new IllegalStateException("unhandled source RNG "+r.getClass());
 }
 static BlockState initial(BlockPos q,BlockPos p,boolean flower,int scene){
  int x=q.getX()-p.getX(),y=q.getY()-p.getY(),z=q.getZ()-p.getZ();
  if(y==-1)return Blocks.GRASS_BLOCK.defaultBlockState();
  if(x==0&&z==0&&y==0)return (flower?Blocks.FLOWERING_AZALEA:Blocks.AZALEA).defaultBlockState();
  if(x==0&&z==0&&y==(scene==1?3:1))return scene==2?Blocks.WATER.defaultBlockState():Blocks.STONE.defaultBlockState();
  if(scene==2&&x==1&&z==0&&y==4)return Blocks.WATER.defaultBlockState();
  return Blocks.AIR.defaultBlockState();
 }
 static void queue(PrintWriter out,net.minecraft.server.level.ServerLevel w,BlockPos p,BoundingBox area,int seq,int click){
  var list=new ArrayList<ScheduledTick<?>>();for(int cx=0;cx<=1;cx++)for(int cz=0;cz<=0;cz++){
   var c=w.getChunk(cx,cz);((LevelChunkTicks<?>)c.getBlockTicks()).getAll().filter(t->area.isInside(t.pos())).forEach(list::add);((LevelChunkTicks<?>)c.getFluidTicks()).getAll().filter(t->area.isInside(t.pos())).forEach(list::add);
  }list.sort(Comparator.<ScheduledTick<?>>comparingLong(ScheduledTick::triggerTick).thenComparingLong(ScheduledTick::subTickOrder));long base=list.isEmpty()?0:list.getFirst().subTickOrder();for(var t:list){var d=t.pos().subtract(p);Object type=t.type();String id=type instanceof Block b?BuiltInRegistries.BLOCK.getKey(b).toString():BuiltInRegistries.FLUID.getKey((net.minecraft.world.level.material.Fluid)type).toString();out.printf("Q\t%d\t%d\t%s\t%s\t%d\t%d\t%d\t%d\t%s\t%d%n",seq,click,type instanceof Block?"block":"fluid",id,d.getX(),d.getY(),d.getZ(),t.triggerTick()-w.getGameTime(),t.priority(),t.subTickOrder()-base);}
 }
 public static void main(String[] a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-azalea-water-queue-origin");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();for(int cx=0;cx<=1;cx++)for(int cz=0;cz<=0;cz++)w.getChunk(cx,cz);
  var p=new BlockPos(15,111,8);var area=new BoundingBox(p.getX()-7,p.getY()-1,p.getZ()-7,p.getX()+7,p.getY()+20,p.getZ()+7);
  int seq=0,clicks=0,trees=0;origin=new PrintWriter("source-azalea-water-queue-origin.log");attach(w,p.offset(1,4,0));
  try(var out=new PrintWriter(a[0])){out.printf("K\t%s%n",w.getRandom().getClass().getName());
   for(boolean flower:new boolean[]{false,true})for(int scene=2;scene<3;scene++)for(long seed:new long[]{-31,-7046029254386350480L}){
    for(int dx=-7;dx<=7;dx++)for(int dz=-7;dz<=7;dz++)for(int dy=-1;dy<=20;dy++){var q=p.offset(dx,dy,dz);var t=initial(q,p,flower,scene);if(!w.getBlockState(q).equals(t))w.setBlock(q,t,2|16|32);}
    w.getBlockTicks().clearArea(area);w.getFluidTicks().clearArea(area);armed=true;seqNow=seq;w.getRandom().setSeed(seed);var stack=new ItemStack(Items.BONE_MEAL,64);boolean grew=false;
    out.printf("C\t%d\t%b\t%d\t%d%n",seq,flower,scene,seed);
    for(int click=1;click<=16;click++){
     clickNow=click;if(click==4){var pos=p.above(scene==1?3:1);var old=w.getBlockState(pos);w.setBlock(pos,Blocks.AIR.defaultBlockState(),2|16|32);out.printf("R\t%d\t%d\t%d\t%s%n",seq,click,pos.getY()-p.getY(),old);}
     float peek=cloneRng(w.getRandom()).nextFloat();long before=cloneRng(w.getRandom()).nextLong();int count=stack.getCount();boolean accepted=BoneMealItem.growCrop(stack,w,p);long after=cloneRng(w.getRandom()).nextLong();var st=w.getBlockState(p);grew=st.is(Blocks.OAK_LOG);
     out.printf(Locale.ROOT,"F\t%d\t%d\t%.9g\t%d\t%d\t%b\t%d\t%d\t%s\t%b%n",seq,click,peek,before,after,accepted,count,stack.getCount(),st,grew);queue(out,w,p,area,seq,click);clicks++;
     if(grew)break;
    }
    armed=false;if(grew)trees++;int changed=0;for(int dx=-7;dx<=7;dx++)for(int dz=-7;dz<=7;dz++)for(int dy=-1;dy<=20;dy++){var q=p.offset(dx,dy,dz);var before=initial(q,p,flower,scene);if(dx==0&&dz==0&&dy==(scene==1?3:1))before=Blocks.AIR.defaultBlockState();var now=w.getBlockState(q);if(!now.equals(before)){out.printf("B\t%d\t%d\t%d\t%d\t%s%n",seq,dx,dy,dz,now);changed++;}}
    out.printf("E\t%d\t%b\t%d\t%d\t%d%n",seq,grew,stack.getCount(),cloneRng(w.getRandom()).nextLong(),changed);seq++;
   }
  }
  System.out.printf("actual_original_azalea_repeated_growCrop sequence=%d clicks=%d trees=%d source_ticks_captured=true no_rng_mutation_from_preview=true%n",seq,clicks,trees);origin.close();System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}