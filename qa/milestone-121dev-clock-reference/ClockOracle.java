import net.minecraft.world.clock.ClockState;
import net.minecraft.world.clock.ServerClockManager;
import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import java.io.*;
public class ClockOracle{
 public static void main(String[] args)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
  try(PrintWriter p=new PrintWriter(args[0])){
   var clock=new ServerClockManager.ServerClockInstance();
   int id=0;
   for(long start:new long[]{-24001,-1,0,11999,23999,191999})
    for(float rate:new float[]{0f,.25f,.7f,1f,2.5f,10f})
     for(boolean paused:new boolean[]{false,true}){
      clock.loadFrom(new ClockState(start,.37f,rate,paused));
      p.printf("C\t%d\t%d\t%.9g\t%.9g\t%b%n",id,start,.37f,rate,paused);
      for(int i=0;i<35;i++){clock.tick();var st=clock.packState();p.printf("T\t%d\t%d\t%d\t%.9g\t%.9g\t%b%n",id,i,st.totalTicks(),st.partialTick(),st.rate(),st.paused());}id++;
     }
  }
 }
}
