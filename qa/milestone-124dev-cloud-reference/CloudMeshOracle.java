import java.io.*;
import java.lang.reflect.*;
import java.nio.*;
import java.util.*;
import javax.imageio.ImageIO;
import net.minecraft.client.renderer.CloudRenderer;
import net.minecraft.client.renderer.CloudRenderer.TextureData;
public class CloudMeshOracle{
 public static void main(String[]args)throws Exception{
   var uf=sun.misc.Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var unsafe=(sun.misc.Unsafe)uf.get(null);
   var renderer=(CloudRenderer)unsafe.allocateInstance(CloudRenderer.class);
   var empty=CloudRenderer.class.getDeclaredMethod("isCellEmpty",int.class);empty.setAccessible(true);
   var pack=CloudRenderer.class.getDeclaredMethod("packCellData",int.class,boolean.class,boolean.class,boolean.class,boolean.class);pack.setAccessible(true);
   var posType=Class.forName("net.minecraft.client.renderer.CloudRenderer$RelativeCameraPos");
   var mesh=CloudRenderer.class.getDeclaredMethod("buildMesh",posType,ByteBuffer.class,int.class,int.class,boolean.class,int.class);mesh.setAccessible(true);
   var img=ImageIO.read(CloudMeshOracle.class.getResourceAsStream("/assets/minecraft/textures/environment/clouds.png"));
   int w=img.getWidth(),h=img.getHeight();long[] cells=new long[w*h];int occupied=0;
   for(int z=0;z<h;z++)for(int x=0;x<w;x++){
      int color=img.getRGB(x,z);if((Boolean)empty.invoke(null,color))continue;
      boolean n=(Boolean)empty.invoke(null,img.getRGB(x,Math.floorMod(z-1,h)));
      boolean e=(Boolean)empty.invoke(null,img.getRGB(Math.floorMod(x+1,w),z));
      boolean s=(Boolean)empty.invoke(null,img.getRGB(x,Math.floorMod(z+1,h)));
      boolean ww=(Boolean)empty.invoke(null,img.getRGB(Math.floorMod(x-1,w),z));
      cells[z*w+x]=(Long)pack.invoke(null,color,n,e,s,ww);occupied++;
   }
   var f=CloudRenderer.class.getDeclaredField("texture");f.setAccessible(true);f.set(renderer,new TextureData(cells,w,h));
   try(var out=new PrintWriter(args[0])){
      out.printf("T\t%d\t%d\t%d%n",w,h,occupied);
      int i=0;
      for(Object p:posType.getEnumConstants())for(boolean fancy:new boolean[]{false,true})
        for(int[] center:new int[][]{{0,0},{w-1,h-1},{-1,-1},{w+9,-h-7},{37,78}})
          for(int radius:new int[]{1,7,16,32,67,171}){
           var buffer=ByteBuffer.allocate(2_000_000);mesh.invoke(renderer,p,buffer,center[0],center[1],fancy,radius);
           byte[] bytes=Arrays.copyOf(buffer.array(),buffer.position());
           out.printf("M\t%d\t%s\t%b\t%d\t%d\t%d\t%d\t%s%n",i++,p.toString(),fancy,center[0],center[1],radius,bytes.length/3,Base64.getEncoder().encodeToString(bytes));
          }
   }
 }
}

