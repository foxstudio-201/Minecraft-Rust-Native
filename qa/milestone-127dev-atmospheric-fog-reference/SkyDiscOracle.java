import java.io.*;import java.lang.reflect.*;import java.util.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.client.renderer.SkyRenderer;import com.mojang.blaze3d.vertex.VertexConsumer;
public class SkyDiscOracle {
 public static void main(String[]args)throws Throwable{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var f=sun.misc.Unsafe.class.getDeclaredField("theUnsafe");f.setAccessible(true);var u=(sun.misc.Unsafe)f.get(null);var renderer=(SkyRenderer)u.allocateInstance(SkyRenderer.class);var build=SkyRenderer.class.getDeclaredMethod("buildSkyDisc",VertexConsumer.class,float.class);build.setAccessible(true);
 try(var out=new PrintWriter(args[0])){for(float y:new float[]{16f,-16f}){var vertices=new ArrayList<float[]>();var sink=(VertexConsumer)Proxy.newProxyInstance(VertexConsumer.class.getClassLoader(),new Class[]{VertexConsumer.class},(p,m,a)->{if(m.getName().equals("addVertex")&&a.length==3){vertices.add(new float[]{((Number)a[0]).floatValue(),((Number)a[1]).floatValue(),((Number)a[2]).floatValue()});return p;}throw new UnsupportedOperationException(m.toString());});build.invoke(renderer,sink,y);for(int i=0;i<vertices.size();i++){var p=vertices.get(i);out.printf(Locale.ROOT,"%s\t%d\t%s\t%s\t%s%n",y,i,p[0],p[1],p[2]);}}}
 }
}
