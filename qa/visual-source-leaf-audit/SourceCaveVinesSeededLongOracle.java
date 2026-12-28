import java.io.*;import java.util.*;import java.nio.file.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.entity.item.*;import net.minecraft.world.item.*;import net.minecraft.core.*;import net.minecraft.tags.BlockTags;import net.minecraft.world.phys.Vec3;import net.minecraft.util.RandomSource;
public class SourceCaveVinesSeededLongOracle {
 static String vec(Vec3 v){return String.format(Locale.ROOT,"%.12f\t%.12f\t%.12f",v.x,v.y,v.z);}
 static void scenario(PrintWriter out,ServerLevel w,String label,double y,int phase,double initialFall,long seed){
  var item=new ItemEntity(w,8.5,y,8.5,new ItemStack(Items.NETHERITE_INGOT));item.setId(10000+phase);item.getRandom().setSeed(seed);
  item.setDeltaMovement(new Vec3(0,-.4,0));item.fallDistance=initialFall;item.setOnGround(false);
  for(int t=0;t<=60;t++){
   if(t>0)w.tickNonPassenger(item);
   out.printf(Locale.ROOT,"N\t%s\t%d\t%d\t%.4f\t%d\t%s\t%s\t%.12f\t%b\t%b\t%d\t%b%n",label,phase,seed,y,t,vec(item.position()),vec(item.getDeltaMovement()),item.fallDistance,item.onGround(),item.noPhysics,item.tickCount,item.isRemoved());
  }
  long next=item.getRandom().nextLong();int calls=-1;var ref=RandomSource.create(seed);
  for(int k=0;k<=76;k++){ref.setSeed(seed);for(int n=0;n<k;n++)ref.nextFloat();if(ref.nextLong()==next){calls=k;break;}}
  out.printf(Locale.ROOT,"G\t%s\t%d\t%d\t%.4f\t%s\t%d\t%d%n",label,phase,seed,y,item.getRandom().getClass().getName(),next,calls);
 }
 public static void main(String[]a){try{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("isolated-source-cave-vines-seeded-long");
  var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);
  int flags=2|16|32;for(int x=6;x<=10;x++)for(int z=6;z<=10;z++){w.setBlock(new BlockPos(x,110,z),Blocks.STONE.defaultBlockState(),flags);w.setBlock(new BlockPos(x,111,z),Blocks.POWDER_SNOW.defaultBlockState(),flags);for(int y=112;y<=122;y++)w.setBlock(new BlockPos(x,y,z),Blocks.AIR.defaultBlockState(),flags);}
  var p=new BlockPos(8,114,8);w.setBlock(p.above(),Blocks.STONE.defaultBlockState(),flags);
  try(var out=new PrintWriter(a[0])){
   for(boolean body:new boolean[]{false,true})for(boolean berries:new boolean[]{false,true}){
    var head=Blocks.CAVE_VINES.defaultBlockState().setValue(CaveVines.BERRIES,berries);var state=body?Blocks.CAVE_VINES_PLANT.defaultBlockState().setValue(CaveVines.BERRIES,berries):head;
    w.setBlock(p.below(),Blocks.AIR.defaultBlockState(),flags);w.setBlock(p,state,flags);if(body)w.setBlock(p.below(),head,flags);
    if(!state.canSurvive(w,p)||!state.is(BlockTags.FALL_DAMAGE_RESETTING)||!state.is(BlockTags.CLIMBABLE)||body&&!head.canSurvive(w,p.below()))throw new AssertionError("invalid supported source");
    out.printf("V\t%s\t%s\t%b\t%b\t%b%n",state,w.getBlockState(p.below()),state.canSurvive(w,p),state.is(BlockTags.FALL_DAMAGE_RESETTING),state.is(BlockTags.CLIMBABLE));
    for(double y:new double[]{114.2,114.9})for(double fall:new double[]{0.,3.})for(int phase=0;phase<4;phase++)for(long seed:new long[]{0,2641})scenario(out,w,(body?"body":"head")+"_berries_"+berries+"_fall_"+(int)fall,y,phase,fall,seed);
   }
  }
  System.exit(0);
 }catch(Throwable t){t.printStackTrace();System.exit(1);}}
}