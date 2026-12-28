import java.io.*;import java.lang.reflect.*;import net.minecraft.client.DeltaTracker;import net.minecraft.client.renderer.chunk.TranslucencyPointOfView;import net.minecraft.world.phys.Vec3;import net.minecraft.core.SectionPos;
public class SourceWaterFrameSchedulerOracle{
 static Field f(Class<?> c,String n)throws Exception{var x=c.getDeclaredField(n);x.setAccessible(true);return x;}
 public static void main(String[]a)throws Exception{
 try(var out=new PrintWriter(a[0])){
 var timer=new DeltaTracker.Timer(20,0,x->x);var last=f(timer.getClass(),"lastMs");var residual=f(timer.getClass(),"deltaTickResidual");
 // Source runTick branch order directly reproduced; timer and POV actual source methods.
 int[][] seq={{0,1,0,0},{16,1,0,0},{35,1,0,0},{50,1,0,0},{66,1,0,0},{210,1,0,0},{225,0,0,0},{310,0,0,0},{330,1,0,0},{381,1,1,0},{432,1,1,0},{483,1,1,1},{535,1,1,1},{585,1,0,1},{610,1,0,0},{660,1,0,0},{1160,1,0,0},{1161,1,0,0}};
 int advances=0;for(int i=0;i<seq.length;i++){var s=seq[i];int elapsed=s[1]==1?timer.advanceGameTime(s[0]):0;boolean atlas=s[1]==1&&elapsed>0&&s[3]==0;if(atlas)advances++;timer.updatePauseState(s[2]==1);timer.updateFrozenState(s[3]==1);out.printf("T\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%s\t%s%n",i,s[0],s[1],s[2],s[3],elapsed,atlas?1:0,advances,last.getLong(timer),residual.getFloat(timer));}
 var x=f(TranslucencyPointOfView.class,"x");var y=f(TranslucencyPointOfView.class,"y");var z=f(TranslucencyPointOfView.class,"z");int k=0;
 for(int sx:new int[]{-2,0,2})for(int sy:new int[]{-4,0,10})for(int sz:new int[]{-2,0,2})for(double dx:new double[]{-33,-16.001,-16,-.001,0,15.999,16,32})for(double dy:new double[]{-.001,0,16})for(double dz:new double[]{-.001,0,16}){double cx=sx*16+dx,cy=sy*16+dy,cz=sz*16+dz;var p=TranslucencyPointOfView.of(new Vec3(cx,cy,cz),SectionPos.asLong(sx,sy,sz));out.printf("P\t%d\t%d\t%d\t%d\t%s\t%s\t%s\t%d\t%d\t%d\t%b%n",k++,sx,sy,sz,cx,cy,cz,x.getInt(p),y.getInt(p),z.getInt(p),p.isAxisAligned());}
 }}
}