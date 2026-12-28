import java.io.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;
import net.minecraft.world.level.block.Blocks;import net.minecraft.core.BlockPos;import net.minecraft.util.RandomSource;import net.minecraft.util.random.WeightedList;
public class SourceRootedDirtWeightedOracle {
 public static void main(String[] a)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var s=Blocks.ROOTED_DIRT.defaultBlockState();var list=WeightedList.of(0,90,180,270);var rng=RandomSource.createThreadLocalInstance(0);
  int[] coords={-30000000,-6081,-17,-16,-15,-1,0,1,15,16,17,7104,29999999};
  int[] ys={-64,-63,-17,-16,-1,0,15,16,63,111,319};int n=0;int[] counts=new int[4];
  try(var out=new PrintWriter("source-rooted-dirt-weighted.tsv")){
   for(int x:coords)for(int y:ys)for(int z:coords){var p=new BlockPos(x,y,z);long seed=s.getSeed(p);rng.setSeed(seed);int rot=list.getRandomOrThrow(rng);long next=rng.nextLong();out.printf("W\t%d\t%d\t%d\t%d\t%d\t%d\t%d%n",x,y,z,seed,rot/90,rot,next);counts[rot/90]++;n++;}
  }System.out.printf("actual_source_blockstate_getSeed_weightedList_getRandomOrThrow_threadLocal_rng_cases=%d counts=%s%n",n,java.util.Arrays.toString(counts));
 }
}