import java.io.*;import java.util.*;import java.util.zip.*;import java.lang.reflect.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.client.Camera;import net.minecraft.client.particle.SingleQuadParticle;import net.minecraft.client.renderer.texture.*;import net.minecraft.client.renderer.state.level.QuadParticleRenderState;import net.minecraft.client.resources.metadata.animation.FrameSize;import net.minecraft.resources.Identifier;import com.mojang.blaze3d.platform.NativeImage;import com.mojang.blaze3d.vertex.VertexConsumer;import net.minecraft.util.LightCoordsUtil;
public class SourceSporeParticleBillboardOracle{
 static class Cam extends Camera{void set(double x,double y,double z,float yaw,float pitch){setPosition(x,y,z);setRotation(yaw,pitch);}}
 // Source original SingleQuadParticle.extract and QuadParticleRenderState.buildLayer;
 // synthetic stable endpoints/light/size, original source sprite and color. No client world or GPU.
 static class P extends SingleQuadParticle{
  final int light;
  P(TextureAtlasSprite sprite,double[] old,double[] pos,float size,int light){super(null,pos[0],pos[1],pos[2],sprite);this.light=light;xo=old[0];yo=old[1];zo=old[2];quadSize=size;setColor(.32f,.5f,.22f);setAlpha(1f);}
  public Layer getLayer(){return Layer.OPAQUE;}
  protected int getLightCoords(float a){return light;}
 }
 public static void main(String[]a)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var ctor=TextureAtlasSprite.class.getDeclaredConstructor(Identifier.class,SpriteContents.class,int.class,int.class,int.class,int.class,int.class);ctor.setAccessible(true);
  try(var z=new ZipFile(a[0]);var out=new PrintWriter(a[1])){
   var pipe=SingleQuadParticle.Layer.OPAQUE.pipelineProvider().apply(null);out.printf("P\t%s\t%b\t%s\t%s\t%s\t%s\t%s%n",SingleQuadParticle.Layer.OPAQUE.textureAtlasLocation(),pipe.isCull(),pipe.getPrimitiveTopology(),pipe.getDepthStencilState(),pipe.getColorTargetStates(),pipe.getShaderDefines(),pipe.getShaders());
   var image=NativeImage.read(z.getInputStream(z.getEntry("assets/minecraft/textures/particle/drip_fall.png")));var contents=new SpriteContents(Identifier.parse("minecraft:drip_fall"),new FrameSize(8,8),image);var sprite=ctor.newInstance(Identifier.parse("minecraft:qa_particle_atlas"),contents,64,64,16,24,0);
   int n=0,verts=0;for(double[] camera:new double[][]{{8.5,112.5,10.5},{-6072.12345,111.25,-1480.54321}}){
    double[] old={camera[0]+.125,camera[1]-.25,camera[2]-1.75},pos={camera[0]+.35,camera[1]-.52,camera[2]-2.125};
    for(float yaw:new float[]{0,45,90,180,-73})for(float pitch:new float[]{-60,-15,0,30})for(float partial:new float[]{0,.37f,1})for(float size:new float[]{.05f,.1f,.17f})for(int light:new int[]{LightCoordsUtil.pack(0,0),LightCoordsUtil.pack(7,9),LightCoordsUtil.pack(15,15)}){
      int i=n++;var cam=new Cam();cam.set(camera[0],camera[1],camera[2],yaw,pitch);var p=new P(sprite,old,pos,size,light);var state=new QuadParticleRenderState();p.extract(state,cam,partial);
      var quat=cam.rotation();
      out.printf(Locale.ROOT,"C\t%d\t%.12f\t%.12f\t%.12f\t%.9g\t%.9g\t%.9g\t%.9g\t%d\t%.12f\t%.12f\t%.12f\t%.12f\t%.12f\t%.12f\t%.9g\t%.9g\t%.9g\t%.9g%n",i,camera[0],camera[1],camera[2],yaw,pitch,partial,size,light,old[0],old[1],old[2],pos[0],pos[1],pos[2],quat.x,quat.y,quat.z,quat.w);
      var vcount=new int[]{0};float[] xyzuv=new float[5];int[] tint=new int[1];
      var sink=(VertexConsumer)Proxy.newProxyInstance(VertexConsumer.class.getClassLoader(),new Class[]{VertexConsumer.class},(obj,m,args)->{switch(m.getName()){
       case "addVertex"->{for(int j=0;j<3;j++)xyzuv[j]=(Float)args[j];}
       case "setUv"->{xyzuv[3]=(Float)args[0];xyzuv[4]=(Float)args[1];}
       case "setColor"->{tint[0]=(Integer)args[0];}
       case "setLight"->{out.printf(Locale.ROOT,"V\t%d\t%d\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%08x\t%d%n",i,vcount[0]++,xyzuv[0],xyzuv[1],xyzuv[2],xyzuv[3],xyzuv[4],tint[0],(Integer)args[0]);}
       default->throw new AssertionError(m.toString());}return obj;});
      if(state.layers().size()!=1||!state.layers().contains(SingleQuadParticle.Layer.OPAQUE))throw new AssertionError("source opaque group");state.buildLayer(SingleQuadParticle.Layer.OPAQUE,sink);if(vcount[0]!=4)throw new AssertionError(vcount[0]);verts+=vcount[0];
    }
   }
   if(n!=1080||verts!=4320)throw new AssertionError(n+" "+verts);System.out.printf("source_quad_cases=%d vertices=%d%n",n,verts);sprite.close();
  }
 }
}