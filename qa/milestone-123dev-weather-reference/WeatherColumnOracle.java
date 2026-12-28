import java.io.*;
import java.lang.reflect.*;
import java.util.*;
import net.minecraft.client.Minecraft;
import net.minecraft.client.renderer.WeatherEffectRenderer;
import net.minecraft.client.renderer.WeatherEffectRenderer.ColumnInstance;
import net.minecraft.world.phys.Vec3;
import net.minecraft.util.RandomSource;
import net.minecraft.util.LightCoordsUtil;
import com.mojang.blaze3d.vertex.VertexConsumer;
public class WeatherColumnOracle {
 public static void main(String[]args)throws Exception{
    // This source-only numerical fixture does not start a Minecraft client. Its
    // placeholder singleton supplies null GPU handles; only the original constructor
    // direction table and CPU column methods are invoked.
    var uf=sun.misc.Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var unsafe=(sun.misc.Unsafe)uf.get(null);
    var fake=(Minecraft)unsafe.allocateInstance(Minecraft.class);
    var singleton=Minecraft.class.getDeclaredField("instance");singleton.setAccessible(true);singleton.set(null,fake);
    var renderer=new WeatherEffectRenderer();
    var rain=WeatherEffectRenderer.class.getDeclaredMethod("createRainColumnInstance",RandomSource.class,long.class,int.class,int.class,int.class,int.class,int.class,float.class);
    var snow=WeatherEffectRenderer.class.getDeclaredMethod("createSnowColumnInstance",RandomSource.class,long.class,int.class,int.class,int.class,int.class,int.class,float.class);
    var prepare=WeatherEffectRenderer.class.getDeclaredMethod("prepareInstances",VertexConsumer.class,List.class,Vec3.class,float.class,int.class,float.class);
    rain.setAccessible(true);snow.setAccessible(true);prepare.setAccessible(true);
    try(var out=new PrintWriter(args[0])){
      int i=0;
      int[][] points={{-12,7},{15,-16},{0,0},{-1,-1},{32761,-32762},{-2465,8424}};
      for(boolean isSnow:new boolean[]{false,true})for(int[] pos:points)for(long time:new long[]{0,127,511,512,131071,131072,23456789L,-1L})for(float partial:new float[]{0,.37f,.99f}){
       int x=pos[0],z=pos[1],bottom=-4+(i%9),top=bottom+5+(i%14);
       int light=LightCoordsUtil.pack(i%16,(i*3)%16);
       int seed=x*x*3121+x*45238971 ^ z*z*418711+z*13761;
       var r=RandomSource.create(seed);
       var c=(ColumnInstance)(isSnow?snow:rain).invoke(renderer,r,time,x,bottom,top,z,light,partial);
       int dx= i%7-3,dz=(i/7)%7-3;if(dx==0&&dz==0)dx=1;
       var camera=new Vec3(x-dx+.37,top-3.25,z-dz+.81);
       float alpha=isSnow?.8f:1f;int radius=10;float intensity=.73f;
       out.printf(Locale.ROOT,"C\t%d\t%b\t%d\t%d\t%d\t%d\t%d\t%s\t%d\t%s\t%s\t%s\t%s\t%d\t%s%n",i,isSnow,time,x,z,bottom,top,Float.toString(partial),light,Double.toString(camera.x),Double.toString(camera.y),Double.toString(camera.z),Float.toString(alpha),radius,Float.toString(intensity));
       out.printf(Locale.ROOT,"I\t%d\t%s\t%s\t%d\t%d%n",i,Float.toString(c.uOffset()),Float.toString(c.vOffset()),c.lightCoords(),r.nextLong());
       final int id=i;
       final float[] values=new float[5];final int[] color=new int[1];final int[] vtx={0};
       var consumer=(VertexConsumer)Proxy.newProxyInstance(VertexConsumer.class.getClassLoader(),new Class[]{VertexConsumer.class},(proxy,m,a)->{
          switch(m.getName()){
             case "addVertex":for(int n=0;n<3;n++)values[n]=(Float)a[n];break;
             case "setUv":values[3]=(Float)a[0];values[4]=(Float)a[1];break;
             case "setColor":color[0]=(Integer)a[0];break;
             case "setLight":out.printf(Locale.ROOT,"V\t%d\t%d\t%s\t%s\t%s\t%s\t%s\t%d\t%d%n",id,vtx[0]++,Float.toString(values[0]),Float.toString(values[1]),Float.toString(values[2]),Float.toString(values[3]),Float.toString(values[4]),color[0],(Integer)a[0]);break;
             default:throw new UnsupportedOperationException(m.toString());
          }
          return proxy;
       });
       prepare.invoke(renderer,consumer,List.of(c),camera,alpha,radius,intensity);
       i++;
      }
    }
 }
}
