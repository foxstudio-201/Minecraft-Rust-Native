import java.io.*;import java.util.*;import java.nio.file.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.*;import net.minecraft.world.entity.*;import net.minecraft.world.entity.item.*;import net.minecraft.world.item.*;import net.minecraft.core.*;import net.minecraft.world.phys.*;import net.minecraft.world.phys.shapes.*;import net.minecraft.tags.BlockTags;import net.minecraft.util.RandomSource;
public class SourceItemInsideRayNoPhysicsOracle {
 static final BlockPos p=new BlockPos(8,114,8);
 static final int FLAGS=2|16|32;
 static void reset(ServerLevel w){for(int x=5;x<=11;x++)for(int z=5;z<=11;z++){w.setBlock(new BlockPos(x,110,z),Blocks.STONE.defaultBlockState(),FLAGS);for(int y=111;y<=119;y++)w.setBlock(new BlockPos(x,y,z),Blocks.AIR.defaultBlockState(),FLAGS);}}
 static void setup(ServerLevel w,String kind){
  reset(w); var state=Blocks.VINE.defaultBlockState().setValue(VineBlock.NORTH,true);
  if(kind.equals("vine"))w.setBlock(p.north(),Blocks.STONE.defaultBlockState(),FLAGS);
  else{w.setBlock(p.above(),Blocks.STONE.defaultBlockState(),FLAGS);state=kind.equals("head")?Blocks.CAVE_VINES.defaultBlockState():Blocks.CAVE_VINES_PLANT.defaultBlockState();if(kind.equals("body"))w.setBlock(p.below(),Blocks.CAVE_VINES.defaultBlockState(),FLAGS);}
  w.setBlock(p,state,FLAGS);
  if(!state.canSurvive(w,p)||!state.is(BlockTags.FALL_DAMAGE_RESETTING))throw new AssertionError("unsupported "+kind);
 }
 static String vec(Vec3 v){return String.format(Locale.ROOT,"%.12f\t%.12f\t%.12f",v.x,v.y,v.z);}
 static Vec3 point(double x,double y,double z){return new Vec3(8+x,114+y,8+z);}
 static void ray(PrintWriter out,ServerLevel w,String kind,int i,Vec3 from,Vec3 to){
  var item=new ItemEntity(w,to.x,to.y,to.z,new ItemStack(Items.NETHERITE_INGOT));
  item.fallDistance=3.;item.setOnGround(false);item.noPhysics=false;
  var state=w.getBlockState(p);var shape=state.getEntityInsideCollisionShape(w,p,item);var hit=shape.clip(from,to,p);
  item.applyEffectsFromBlocks(from,to);
  out.printf(Locale.ROOT,"R\t%s\t%d\t%s\t%s\t%b\t%s\t%.12f\t%s\t%b%n",kind,i,vec(from),vec(to),hit!=null,hit==null?"none":hit.getDirection().getName(),item.fallDistance,shape.bounds(),item.noPhysics);
 }
 static void physicsSetup(ServerLevel w,String name){
  reset(w);
  if(name.startsWith("ceiling")){w.setBlock(p.above(),Blocks.STONE.defaultBlockState(),FLAGS);w.setBlock(p,Blocks.CAVE_VINES.defaultBlockState(),FLAGS);w.setBlock(new BlockPos(8,111,8),Blocks.POWDER_SNOW.defaultBlockState(),FLAGS);return;}
  if(!name.equals("air"))w.setBlock(p,Blocks.STONE.defaultBlockState(),FLAGS);
  if(name.equals("blocked")||name.equals("partial"))for(Direction d:Direction.values())w.setBlock(p.relative(d),Blocks.STONE.defaultBlockState(),FLAGS);
  if(name.equals("partial"))w.setBlock(p.north(),Blocks.MUD.defaultBlockState(),FLAGS);
 }
 static Vec3 start(String name){
  return switch(name){
   case "north"->point(.5,.35,.05);case "south"->point(.5,.35,.95);case "west"->point(.05,.35,.5);case "east"->point(.95,.35,.5);case "up"->point(.5,.8,.5);
   case "tie","blocked","partial","air"->point(.5,.35,.5);
   case "ceiling_overlap"->point(.5,.9,.5);case "ceiling_clean"->point(.5,.7,.5);default->throw new AssertionError();
  };
 }
 static void physics(PrintWriter out,ServerLevel w,String name,int phase,long seed,int horizon){
  Vec3 pos=start(name),velocity=name.startsWith("ceiling")?new Vec3(0,-.4,0):new Vec3(.042,-.12,.063);
  var item=new ItemEntity(w,pos.x,pos.y,pos.z,new ItemStack(Items.NETHERITE_INGOT));
  item.setId(10000+phase); item.getRandom().setSeed(seed);item.setDeltaMovement(velocity);item.fallDistance=3.;item.setOnGround(false);
  for(int t=0;t<=horizon;t++){
   if(t>0)w.tickNonPassenger(item);
   out.printf(Locale.ROOT,"N\t%s\t%d\t%d\t%d\t%d\t%s\t%s\t%.12f\t%b\t%b\t%d\t%b%n",name,phase,seed,horizon,t,vec(item.position()),vec(item.getDeltaMovement()),item.fallDistance,item.onGround(),item.noPhysics,item.tickCount,item.isRemoved());
  }
  long next=item.getRandom().nextLong();int calls=-1;var ref=RandomSource.create(seed);for(int k=0;k<=horizon+16;k++){ref.setSeed(seed);for(int n=0;n<k;n++)ref.nextFloat();if(ref.nextLong()==next){calls=k;break;}}
  out.printf("G\t%s\t%d\t%d\t%d\t%s\t%d\t%d%n",name,phase,seed,horizon,item.getRandom().getClass().getName(),next,calls);
 }
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-item-ray-no-physics");
  var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);
  try(var out=new PrintWriter(a[0])){
   for(String kind:new String[]{"vine","head","body"}){setup(w,kind);int i=0;
    for(double x:new double[]{-.125,-.124,-.000001,0,.000001,.5,.999999,1,1.000001,1.124,1.125})for(double z:new double[]{.5,-.124,1.124})for(double[] ys:new double[][]{{.2,-.3},{-.24,-.8},{-.001,.5},{.5,.5},{.5,.5001},{.5,.501},{1.1,.9},{1.3,-.5}})ray(out,w,kind,i++,point(x,ys[0],z),point(x,ys[1],z));
    for(double[] v:new double[][]{{-.2,.5,.5,.6,.5,.5},{-.2,.5,-.2,.6,.5,.6},{-.05,-.05,.5,.5,.5,.5},{.5,.5,.5,1.2,.5,.5},{-.05,.5,.5,-.05,.5,.6},{.2,.7,.2,.8,.2,.8},{-.2,.2,.5,.8,.6,.5},{-.2,.6,.5,.8,.2,.5},{.999999,.2,.5,1.000001,.2,.5}})ray(out,w,kind,i++,point(v[0],v[1],v[2]),point(v[3],v[4],v[5]));
   }
   for(String name:new String[]{"north","south","west","east","up","tie","blocked","partial","air","ceiling_overlap","ceiling_clean"}){physicsSetup(w,name);for(int phase=0;phase<4;phase++)for(long seed:new long[]{0,1,2641})for(int horizon:new int[]{1,5,12})physics(out,w,name,phase,seed,horizon);}
  }
  System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}