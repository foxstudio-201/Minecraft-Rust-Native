import net.minecraft.world.level.levelgen.XoroshiroRandomSource;
import net.minecraft.world.level.levelgen.synth.PerlinNoise;
public class NoiseOracle{
 public static void main(String[] args){
   long[] seeds={0,1,-1,2641,-2641,Long.MIN_VALUE,Long.MAX_VALUE,0x123456789ABCDEFL};
   int[] bounds={1,2,3,7,17,31,256,1000,2147483647};
   for(long seed:seeds){
     var r=new XoroshiroRandomSource(seed);
     for(int i=0;i<512;i++){
       int bound=bounds[i%bounds.length];long a=r.nextLong();int b=r.nextInt(bound);long d=Double.doubleToLongBits(r.nextDouble());
       System.out.printf("rng\t%d\t%d\t%d\t%d\t%016x%n",seed,bound,a,b,d);
     }
     var n=new PerlinNoise(new XoroshiroRandomSource(seed));
     for(int i=0;i<1024;i++){
       double x=(i%64-32)*.3125,y=((i*17)%128-64)*.0625,z=((i*127)%97-48)*.125;
       if(i%16==0)x+=33554432.0;
       if(i%17==0)y-=16777216.0;
       if(i%19==0)z-=33554432.0;
       System.out.printf(java.util.Locale.ROOT,"noise\t%d\t%.17g\t%.17g\t%.17g\t%08x%n",seed,x,y,z,Float.floatToIntBits(n.get(x,y,z)));
     }
   }
 }
}
