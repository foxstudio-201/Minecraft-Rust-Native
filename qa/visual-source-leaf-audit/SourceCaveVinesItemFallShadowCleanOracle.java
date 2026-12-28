import java.io.*;import java.util.*;import java.nio.file.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.*;import net.minecraft.world.entity.*;import net.minecraft.world.entity.item.*;import net.minecraft.world.item.*;import net.minecraft.core.*;import net.minecraft.tags.BlockTags;import net.minecraft.world.phys.Vec3;
public class SourceCaveVinesItemFallShadowCleanOracle {
 static java.lang.reflect.Field fi;
 static void scenario(PrintWriter out,ServerLevel w,String label,double y,int phase,double initialFall)throws Exception{
  var item=new ItemEntity(w,8.5,y,8.5,new ItemStack(Items.NETHERITE_INGOT)); item.setId(10000+phase);
  item.setDeltaMovement(new Vec3(0,-.4,0));item.fallDistance=initialFall;item.setOnGround(false);
  for(int t=0;t<=60;t++){
   if(t>0)w.tickNonPassenger(item);
   float modifier=((EntityFluidInteraction)fi.get(item)).getFallDistanceMultiplier();
   out.printf(Locale.ROOT,"T\t%s\t%.4f\t%d\t%.12f\t%.12f\t%b\t%.12f\t%d\t%d\t%d\t%d\t%b\t%b\t%.9g\t%b%n",label,y,t,item.getY(),item.getDeltaMovement().y,item.onGround(),item.fallDistance,item.getId(),Math.floorMod(item.getId(),4),item.tickCount,Math.floorMod(item.tickCount+item.getId(),4),item.isInWater(),item.isInLava(),modifier,item.isRemoved());
  }
 }
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
  fi=Entity.class.getDeclaredField("fluidInteraction");fi.setAccessible(true);
  var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-cave-vine-item-fall-shadow-clean");
  var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);
  var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);
  var w=srv.overworld();w.getChunk(0,0);
  for(int x=6;x<=10;x++)for(int z=6;z<=10;z++){w.setBlock(new BlockPos(x,110,z),Blocks.STONE.defaultBlockState(),2);w.setBlock(new BlockPos(x,111,z),Blocks.POWDER_SNOW.defaultBlockState(),2);for(int y=112;y<=122;y++)w.setBlock(new BlockPos(x,y,z),Blocks.AIR.defaultBlockState(),2);}
  var p=new BlockPos(8,114,8); w.setBlock(p.above(),Blocks.STONE.defaultBlockState(),2);
  try(var out=new PrintWriter(a[0])){
   for(boolean body:new boolean[]{false,true})for(boolean berries:new boolean[]{false,true}){
    var head=Blocks.CAVE_VINES.defaultBlockState().setValue(CaveVines.BERRIES,berries);
    var state=body?Blocks.CAVE_VINES_PLANT.defaultBlockState().setValue(CaveVines.BERRIES,berries):head;
    w.setBlock(p.below(),Blocks.AIR.defaultBlockState(),2|16|32);
    w.setBlock(p,state,2|16|32);
    if(body)w.setBlock(p.below(),head,2|16|32);
    if(!state.canSurvive(w,p)||!state.is(BlockTags.FALL_DAMAGE_RESETTING)||!state.is(BlockTags.CLIMBABLE)||!w.getBlockState(p).equals(state)||body&&!head.canSurvive(w,p.below()))throw new AssertionError("invalid cave vine");
    var sh=state.getShape(w,p);var co=state.getCollisionShape(w,p);
    out.printf("V\t%s\t%s\t%b\t%b\t%b\t%s\t%b\t%s%n",state,w.getBlockState(p.below()),state.canSurvive(w,p),state.is(BlockTags.FALL_DAMAGE_RESETTING),state.is(BlockTags.CLIMBABLE),sh.bounds(),co.isEmpty(),state.getRenderShape());
    for(double y:new double[]{114.2,114.7})for(double fall:new double[]{0.,3.})for(int phase=0;phase<4;phase++)
     scenario(out,w,(body?"body":"head")+"_berries_"+berries+"_fall_"+(int)fall,y,phase,fall);
   }
  }
  var pos=new BlockPos(19,110,2); var c=w.getChunk(pos);
  try(var out=new PrintWriter(a[3])){
   int count=0;for(String ln:Files.readAllLines(Path.of(a[2]))){var v=ln.split("\t");var st=SourceGroundShadowOuterOracle.parse(v[1]);var shape=st.getShape(c,pos);boolean full=st.isCollisionShapeFullBlock(c,pos);out.println("B\t"+v[0]+"\t"+v[1]+"\t"+Block.getId(st)+"\t"+st.getRenderShape()+"\t"+full+"\t"+shape.isEmpty()+"\t"+(shape.isEmpty()?"empty":shape.bounds().toString()));count++;}
   if(count!=861)throw new AssertionError("profile count "+count);out.println("END");
  }
  System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}