import java.io.*;import java.nio.*;import java.nio.file.*;import java.lang.reflect.*;import java.util.*;import java.util.zip.*;
import com.mojang.blaze3d.vertex.*;import com.mojang.blaze3d.platform.NativeImage;import com.google.gson.*;import com.mojang.serialization.JsonOps;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.resources.Identifier;import net.minecraft.client.renderer.chunk.ChunkSectionLayer;import net.minecraft.client.renderer.texture.SpriteContents;import net.minecraft.client.resources.metadata.animation.*;
public class SourceWaterClassicTickOracle{
 record Quad(String name, int x,int y,int z,float[][] v){}
 static Field f(Class<?> c,String n)throws Exception{var x=c.getDeclaredField(n);x.setAccessible(true);return x;}
 static void sort(PrintWriter out,Path source)throws Exception{
 var quads=new ArrayList<Quad>();for(String s:Files.readAllLines(source)){var t=s.split("\t");if(!t[0].equals("Q")||!t[1].equals("0"))continue;float[][] v=new float[4][3];for(int i=0;i<4;i++)for(int k=0;k<3;k++)v[i][k]=Float.parseFloat(t[10+5*i+k]);quads.add(new Quad("water:"+t[2],5,1,6,v));}
 // Synthetic unit-cube ice geometry control (not a second source model bake).
 float[][][] cube={{{0,0,0},{0,0,1},{1,0,1},{1,0,0}},{{0,1,0},{1,1,0},{1,1,1},{0,1,1}},{{0,0,0},{1,0,0},{1,1,0},{0,1,0}},{{1,0,1},{0,0,1},{0,1,1},{1,1,1}},{{0,0,1},{0,0,0},{0,1,0},{0,1,1}},{{1,0,0},{1,0,1},{1,1,1},{1,1,0}}};
 for(int i=0;i<6;i++)quads.add(new Quad("ice_control:"+i,6,1,6,cube[i]));
 var layer=ChunkSectionLayer.TRANSLUCENT;int faceSize=layer.vertexBufferFaceSize(),bakedSize=layer.vertexBufferBakedFaceSize(),n=quads.size(),stride=bakedSize/4;
 ByteBuffer buf=ByteBuffer.allocateDirect(n*(faceSize+bakedSize)).order(ByteOrder.nativeOrder());
 for(int i=0;i<n;i++){var q=quads.get(i);int off=i*faceSize,b=n*faceSize+i*bakedSize;int p=SectionBufferBuilder.packPositionChannel(q.x)|(SectionBufferBuilder.packPositionChannel(q.y)<<8)|(SectionBufferBuilder.packPositionChannel(q.z)<<16);buf.putInt(off,p);buf.putInt(off+20,i);for(int v=0;v<4;v++)for(int k=0;k<3;k++)buf.putFloat(b+stride*v+4*k,q.v[v][k]);}
 var a=new CompactVectorArray(n);MeshData.decodeQuadCentroidsFromPerFaceData(buf,n*4,layer,a,0);
 for(int i=0;i<n;i++){var q=quads.get(i);out.printf(Locale.ROOT,"Q\t%d\t%s\t%d\t%d\t%d\t%.9g\t%.9g\t%.9g%n",i,q.name,q.x,q.y,q.z,a.getX(i),a.getY(i),a.getZ(i));}
 float[][] cameras={{1,2,6.5f},{12,2,6.5f},{5.5f,2,2},{5.5f,2,11},{6,1.5f,6.5f},{5.5f,1.739740789f,6.5f}};
 for(int k=0;k<cameras.length;k++){var c=cameras[k];var o=VertexSorting.byDistance(c[0],c[1],c[2]).sort(a);out.printf("C\t%d\t%s\t%s\t%s%n",k,c[0],c[1],c[2]);for(int i=0;i<o.length;i++)out.printf("O\t%d\t%d\t%d%n",k,i,o[i]);}
 }
 static void anim(PrintWriter out,ZipFile zip,String name,String override)throws Exception{
 String path="assets/minecraft/textures/block/"+name+".png";var image=NativeImage.read(zip.getInputStream(zip.getEntry(path)));var m=zip.getEntry(path+".mcmeta");if(m==null&&override==null){out.println("STATIC\t"+name);image.close();return;}
 String txt=override==null?new String(zip.getInputStream(m).readAllBytes(),java.nio.charset.StandardCharsets.UTF_8):override;
 var obj=JsonParser.parseString(txt).getAsJsonObject();var md=AnimationMetadataSection.CODEC.parse(JsonOps.INSTANCE,obj.get("animation")).getOrThrow();var size=md.calculateFrameSize(image.getWidth(),image.getHeight());var c=new SpriteContents(Identifier.withDefaultNamespace("block/"+name),size,image,Optional.of(md),List.of(),Optional.empty());var ai=f(SpriteContents.class,"animatedTexture").get(c);Class<?> ac=ai.getClass();var fs=(List<?>)f(ac,"frames").get(ai);var ctor=SpriteContents.AnimationState.class.getDeclaredConstructors()[0];ctor.setAccessible(true);var st=(SpriteContents.AnimationState)ctor.newInstance(c,ai,null,null);var frame=f(st.getClass(),"frame");var sub=f(st.getClass(),"subFrame");var ix=f(fs.get(0).getClass(),"index");var tm=f(fs.get(0).getClass(),"time");
 for(int t=0;t<=160;t++){int i=frame.getInt(st),j=sub.getInt(st);var cur=fs.get(i);out.printf("A\t%s\t%d\t%d\t%d\t%d\t%d\t%b%n",override==null?name:"interpolate_control",t,i,ix.getInt(cur),j,tm.getInt(cur),st.needsToDraw());st.tick();}
 c.close();
 }
 public static void main(String[]a)throws Exception{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();try(var out=new PrintWriter(a[2]);var zip=new ZipFile(a[0])){sort(out,Path.of(a[1]));for(String n:List.of("water_still","water_flow","water_overlay","lava_still","lava_flow"))anim(out,zip,n,null);anim(out,zip,"water_still","{\"animation\":{\"frametime\":4,\"frames\":[0,{\"index\":1,\"time\":2},1,2],\"interpolate\":true}}");}}
}