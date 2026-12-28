import java.io.*;import java.lang.reflect.*;import java.util.*;
import net.minecraft.client.renderer.Projection;
import com.mojang.blaze3d.systems.RenderSystem;
import com.mojang.renderpearl.api.device.*;
import com.mojang.renderpearl.api.pipeline.*;
import org.joml.Matrix4f;
public class CloudProjectionOracle {
 public static void main(String[]args)throws Exception{
   DeviceInfo info=new DeviceInfo("qa","qa","qa",false,"opengl",1f,null,null,Set.of(),null,null);
   GpuDevice device=(GpuDevice)Proxy.newProxyInstance(GpuDevice.class.getClassLoader(),new Class[]{GpuDevice.class},(p,m,a)->{if(m.getName().equals("getDeviceInfo"))return info;throw new UnsupportedOperationException(m.toString());});
   RenderSystem.initRenderThread();var field=RenderSystem.class.getDeclaredField("DEVICE");field.setAccessible(true);field.set(null,device);
   var pr=new Projection();var mat=new Matrix4f();
   try(var out=new PrintWriter(args[0])){for(int rd:new int[]{2,3,8,16,32})for(int cr:new int[]{2,16,64,128})for(float fov:new float[]{30f,70f,110f})for(int[] size:new int[][]{{1280,720},{1920,1080},{800,1000},{3440,1440}}){float near=.05f,far=Math.max(rd*16*4,cr*16);pr.setupPerspective(near,far,fov,size[0],size[1]);pr.getMatrix(mat);out.printf(Locale.ROOT,"%d\t%d\t%s\t%d\t%d\t%s\t%s\t%s\t%s\t%s\t%s\t%s%n",rd,cr,fov,size[0],size[1],near,far,mat.m00(),mat.m11(),mat.m22(),mat.m23(),mat.m32());}}
   System.out.println("Original cloud classic depth="+DepthStencilState.DEFAULT+" blend="+BlendFunction.TRANSLUCENT);
 }
}
