import java.io.*;import java.lang.reflect.*;import java.util.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.client.Camera;import net.minecraft.client.renderer.feature.FlameFeatureRenderer;import net.minecraft.client.renderer.entity.state.EntityRenderState;import net.minecraft.client.renderer.texture.TextureAtlasSprite;import net.minecraft.util.Mth;import com.mojang.blaze3d.vertex.*;import org.joml.*;
public class SourceItemFlameFeatureOracle{
 static Field f(Class<?> c,String n)throws Exception{var x=c.getDeclaredField(n);x.setAccessible(true);return x;}
 static TextureAtlasSprite sprite(sun.misc.Unsafe u,float[] uv)throws Exception{var s=(TextureAtlasSprite)u.allocateInstance(TextureAtlasSprite.class);String[] names={"u0","u1","v0","v1"};for(int i=0;i<4;i++)f(TextureAtlasSprite.class,names[i]).setFloat(s,uv[i]);return s;}
 public static void main(String[]a)throws Exception{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var u=(sun.misc.Unsafe)f(sun.misc.Unsafe.class,"theUnsafe").get(null);
 var renderer=(FlameFeatureRenderer)u.allocateInstance(FlameFeatureRenderer.class);var method=FlameFeatureRenderer.class.getDeclaredMethod("prepare",FlameFeatureRenderer.Submit.class,VertexConsumer.class,TextureAtlasSprite.class,TextureAtlasSprite.class);method.setAccessible(true);
 var rot=Camera.class.getDeclaredMethod("setRotation",float.class,float.class);rot.setAccessible(true);var camera=new Camera();
 try(var out=new PrintWriter(a[0])){int id=0;for(float yaw:new float[]{0,45,90,180,-135})for(float pitch:new float[]{-60,0,45})for(int light:new int[]{0,0x00700030,0x00F000F0})for(int uvCase=0;uvCase<2;uvCase++){
 final int cid=id++;var st=new EntityRenderState();st.boundingBoxWidth=.25f;st.boundingBoxHeight=.25f;st.lightCoords=light;st.displayFireAnimation=true;
 rot.invoke(camera,yaw,pitch);var cam=(Quaternionf)f(Camera.class,"rotation").get(camera);var q=Mth.rotationAroundAxis(Mth.Y_AXIS,cam,new Quaternionf());
 var s0=sprite(u,uvCase==0?new float[]{0,1,0,1}:new float[]{.125f,.25f,.375f,.5f});var s1=sprite(u,uvCase==0?new float[]{0,1,0,1}:new float[]{.625f,.75f,.125f,.25f});
 var pose=new PoseStack();pose.translate(1.25f,2.5f,-3.75f);var submit=new FlameFeatureRenderer.Submit(pose.last(),st,q);
 out.printf(Locale.ROOT,"C\t%d\t%.9g\t%.9g\t%d\t%d\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g%n",cid,yaw,pitch,light,uvCase,cam.x,cam.y,cam.z,cam.w,q.x,q.y,q.z,q.w);
 float[] v=new float[8];int[] color=new int[5],ct={0};VertexConsumer vc=(VertexConsumer)Proxy.newProxyInstance(VertexConsumer.class.getClassLoader(),new Class[]{VertexConsumer.class},(o,m,args)->{if(m.isDefault())return InvocationHandler.invokeDefault(o,m,args);switch(m.getName()){
 case "addVertex"->{v[0]=(float)args[0];v[1]=(float)args[1];v[2]=(float)args[2];}
 case "setColor"->{color[0]=(int)args[0];}
 case "setUv"->{v[3]=(float)args[0];v[4]=(float)args[1];}
 case "setUv1"->{color[1]=(int)args[0];color[2]=(int)args[1];}
 case "setUv2"->{color[3]=(int)args[0];color[4]=(int)args[1];}
 case "setNormal"->{v[5]=(float)args[0];v[6]=(float)args[1];v[7]=(float)args[2];out.printf(Locale.ROOT,"V\t%d\t%d\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%08x\t%d\t%d\t%d\t%d\t%.9g\t%.9g\t%.9g%n",cid,ct[0]++,v[0],v[1],v[2],v[3],v[4],color[0],color[1],color[2],color[3],color[4],v[5],v[6],v[7]);}
 default->throw new UnsupportedOperationException(m.toString());}return o;});
 method.invoke(renderer,submit,vc,s0,s1);if(ct[0]!=8)throw new AssertionError(ct[0]);}out.printf("END\t%d%n",id);}
 }
}
