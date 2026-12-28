import java.io.*;import java.util.*;import java.util.zip.*;import java.lang.reflect.*;import java.security.MessageDigest;import com.google.gson.*;import com.mojang.serialization.JsonOps;import net.minecraft.client.renderer.texture.SpriteContents;import net.minecraft.client.resources.metadata.animation.*;import com.mojang.blaze3d.platform.NativeImage;import net.minecraft.resources.Identifier;import it.unimi.dsi.fastutil.ints.Int2ObjectOpenHashMap;
public class HeldAnimationOracle{
 static Field f(Class<?> c,String n)throws Exception{var x=c.getDeclaredField(n);x.setAccessible(true);return x;}
 public static void main(String[]a)throws Exception{try(var z=new ZipFile(a[0]);var o=new PrintWriter("source-magma-actual-animation-state.tsv")){
 String path="assets/minecraft/textures/block/magma.png";var meta=JsonParser.parseReader(new InputStreamReader(z.getInputStream(z.getEntry(path+".mcmeta")))).getAsJsonObject().get("animation");
 var anim=AnimationMetadataSection.CODEC.parse(JsonOps.INSTANCE,meta).getOrThrow();var im=NativeImage.read(z.getInputStream(z.getEntry(path)));var sz=anim.calculateFrameSize(im.getWidth(),im.getHeight());
 try(var sprite=new SpriteContents(Identifier.parse("minecraft:block/magma"),sz,im,Optional.of(anim),List.of(),Optional.empty())){
 var info=f(SpriteContents.class,"animatedTexture").get(sprite);var cl=Class.forName("net.minecraft.client.renderer.texture.SpriteContents$AnimationState");
 var ct=cl.getDeclaredConstructors()[0];ct.setAccessible(true);var types=ct.getParameterTypes();Object[] argv=new Object[types.length];for(int i=0;i<types.length;i++){Class<?> t=types[i];if(t==SpriteContents.class)argv[i]=sprite;else if(t.isInstance(info))argv[i]=info;else if(t.getName().contains("Int2ObjectMap"))argv[i]=new Int2ObjectOpenHashMap<>();else if(t.isArray())argv[i]=Array.newInstance(t.getComponentType(),0);else throw new IllegalStateException("Unknown source AnimationState parameter "+t);}
 var state=ct.newInstance(argv);var tick=cl.getMethod("tick");var need=cl.getMethod("needsToDraw");var frame=f(cl,"frame");var sub=f(cl,"subFrame");var frames=(List<?>)f(info.getClass(),"frames").get(info);
 var idx=f(frames.get(0).getClass(),"index");var duration=f(frames.get(0).getClass(),"time");var hash=MessageDigest.getInstance("SHA-256");var hex=HexFormat.of();
 for(int k=0;k<96;k++){int pos=frame.getInt(state),s=sub.getInt(state),i=idx.getInt(frames.get(pos)),j=idx.getInt(frames.get((pos+1)%frames.size())),t=duration.getInt(frames.get(pos));int mix=(int)((s/(float)t)*1000.0f);byte[] bytes=new byte[16*16*4];for(int y=0;y<16;y++)for(int x=0;x<16;x++){int c=im.getPixel(x,y+i*16),n=im.getPixel(x,y+j*16);for(int b=0;b<4;b++){int shift=new int[]{16,8,0,24}[b];int v0=(c>>>shift)&255,v1=(n>>>shift)&255;bytes[(y*16+x)*4+b]=(byte)Math.round(v0*(1-mix/1000f)+v1*(mix/1000f));}}
 o.printf("%d\t%d\t%d\t%d\t%d\t%d\t%b\t%s%n",k,pos,s,i,j,mix,need.invoke(state),hex.formatHex(hash.digest(bytes)));tick.invoke(state);}
 System.out.printf("actual_java_SpriteContents_AnimationState_ticks=96 raster_mix_reference=96 width=%d height=%d original_frames=%d interpolation=%b%n",sprite.width(),sprite.height(),frames.size(),anim.interpolatedFrames());
 }}}
}

