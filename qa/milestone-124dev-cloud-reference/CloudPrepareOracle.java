import java.io.*;
import java.lang.reflect.*;
import java.nio.*;
import java.util.*;
import javax.imageio.ImageIO;
import net.minecraft.client.CloudStatus;
import net.minecraft.client.renderer.CloudRenderer;
import net.minecraft.client.renderer.CloudRenderer.TextureData;
import net.minecraft.client.renderer.MappableRingBuffer;
import net.minecraft.world.phys.Vec3;
import com.mojang.blaze3d.systems.RenderSystem;
import com.mojang.renderpearl.api.buffers.*;
import com.mojang.renderpearl.api.commands.*;
import com.mojang.renderpearl.api.device.GpuDevice;
public class CloudPrepareOracle{
 static IdentityHashMap<GpuBuffer,ByteBuffer> memory=new IdentityHashMap<>();
 static Field f(Class<?> c,String n)throws Exception{var a=c.getDeclaredField(n);a.setAccessible(true);return a;}
 @SuppressWarnings("unchecked") static <T>T proxy(Class<T> c,InvocationHandler h){return (T)Proxy.newProxyInstance(c.getClassLoader(),new Class[]{c},h);}
 static GpuBuffer buffer(int usage,long size){
  var bytes=ByteBuffer.allocateDirect((int)size).order(ByteOrder.nativeOrder());
  GpuBuffer b=proxy(GpuBuffer.class,(self,m,a)->switch(m.getName()){
   case "size"->size;case "usage"->usage;case "isClosed"->false;case "close"->null;
   case "map"->{bytes.clear();yield new GpuBufferSlice.MappedView(new GpuBufferSlice((GpuBuffer)self,0,size),bytes,()->{});}
   default->throw new UnsupportedOperationException(m.toString());
  });memory.put(b,bytes);return b;
 }
 public static void main(String[]args)throws Exception{
   // Only CPU source prepare is called. OpenGL/Vulkan is not opened; fake buffer
   // transport captures exactly the original CPU uniform writes and face streams.
   GpuFence fence=proxy(GpuFence.class,(p,m,a)->m.getName().equals("awaitCompletion")?true:null);
   CommandEncoder encoder=proxy(CommandEncoder.class,(p,m,a)->{if(m.getName().equals("createFence"))return fence;throw new UnsupportedOperationException(m.toString());});
   GpuDevice device=proxy(GpuDevice.class,(p,m,a)->switch(m.getName()){case "createBuffer"->buffer((int)a[1],(long)a[2]);case "createCommandEncoder"->encoder;default->throw new UnsupportedOperationException(m.toString());});
   RenderSystem.initRenderThread(); f(RenderSystem.class,"DEVICE").set(null,device);
   var renderer=new CloudRenderer();
   var empty=CloudRenderer.class.getDeclaredMethod("isCellEmpty",int.class);empty.setAccessible(true);
   var pack=CloudRenderer.class.getDeclaredMethod("packCellData",int.class,boolean.class,boolean.class,boolean.class,boolean.class);pack.setAccessible(true);
   var img=ImageIO.read(CloudPrepareOracle.class.getResourceAsStream("/assets/minecraft/textures/environment/clouds.png"));
   int w=img.getWidth(),h=img.getHeight();long[] cells=new long[w*h];
   for(int z=0;z<h;z++)for(int x=0;x<w;x++){
      int color=img.getRGB(x,z);if((Boolean)empty.invoke(null,color))continue;
      boolean n=(Boolean)empty.invoke(null,img.getRGB(x,Math.floorMod(z-1,h)));
      boolean e=(Boolean)empty.invoke(null,img.getRGB(Math.floorMod(x+1,w),z));
      boolean s=(Boolean)empty.invoke(null,img.getRGB(x,Math.floorMod(z+1,h)));
      boolean ww=(Boolean)empty.invoke(null,img.getRGB(Math.floorMod(x-1,w),z));
      cells[z*w+x]=(Long)pack.invoke(null,color,n,e,s,ww);
   }
   f(CloudRenderer.class,"texture").set(renderer,new TextureData(cells,w,h));
   var ubo=(MappableRingBuffer)f(CloudRenderer.class,"ubo").get(renderer);
   var xfield=f(CloudRenderer.class,"prevCellX");var zfield=f(CloudRenderer.class,"prevCellZ");var rel=f(CloudRenderer.class,"prevRelativeCameraPos");var count=f(CloudRenderer.class,"quadCount");
   try(var out=new PrintWriter(args[0])){
    int i=0;
    for(double[] p:new double[][]{{.5,69.62,.5},{-8192.25,192.33,-1408.5},{1417.5,196.34,2350.5},{-2941.5,193.,6940.5},{1e6,240.,-1e6}})
      for(long t:new long[]{0,1,399,400,102399,102400,123456789L,-1L})for(float partial:new float[]{0f,.37f,.99f}){
        int color=0xccffffff;float height=192.33f;int range=128;
        renderer.prepare(color,CloudStatus.FANCY,height,range,new Vec3(p[0],p[1],p[2]),t,partial);
        if(count.getInt(renderer)==0)throw new IllegalStateException("Default source cloud mesh absent");
        ByteBuffer data=memory.get(ubo.currentBuffer());
        out.printf(Locale.ROOT,"C\t%d\t%s\t%s\t%s\t%d\t%s\t%s\t%d\t%d\t%s\t%d",i++,Double.toString(p[0]),Double.toString(p[1]),Double.toString(p[2]),t,Float.toString(partial),Float.toString(height),xfield.getInt(renderer),zfield.getInt(renderer),rel.get(renderer),count.getInt(renderer));
        for(int off:new int[]{0,4,8,12,16,20,24,32,36,40})out.printf("\t%s",Float.toString(data.getFloat(off)));
        out.println();
      }
   }
 }
}

