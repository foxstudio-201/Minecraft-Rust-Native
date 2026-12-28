import com.mojang.blaze3d.vertex.*;
import net.minecraft.core.Direction;
import java.lang.reflect.*;
import java.io.*;
public class CrackOracle {
 public static void main(String[] a) throws Exception {
 try(PrintWriter o=new PrintWriter(a[0])){
  final float[] uv=new float[2];
  VertexConsumer v=(VertexConsumer)Proxy.newProxyInstance(VertexConsumer.class.getClassLoader(),new Class[]{VertexConsumer.class},(p,m,args)->{if(m.getName().equals("setUv")){uv[0]=(float)args[0];uv[1]=(float)args[1];}return m.getReturnType()==VertexConsumer.class?p:null;});
  PoseStack stack=new PoseStack();
  for(Direction d:Direction.values()){
   SheetedDecalTextureGenerator g=new SheetedDecalTextureGenerator(v,stack.last(),1f);
   for(float x:new float[]{0f,.125f,.5f,.875f,1f})for(float y:new float[]{0f,.125f,.5f,.875f,1f})for(float z:new float[]{0f,.125f,.5f,.875f,1f}){
    g.addVertex(x,y,z);g.setNormal(d.getStepX(),d.getStepY(),d.getStepZ());
    o.printf("%d\t%d\t%d\t%.8g\t%.8g\t%.8g\t%.9g\t%.9g%n",d.getStepX(),d.getStepY(),d.getStepZ(),x,y,z,uv[0],uv[1]);
   }
  }
 }
 }
}
