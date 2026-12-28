import java.io.*;import java.nio.file.*;import java.util.*;import java.util.zip.*;import com.google.gson.*;import com.mojang.serialization.JsonOps;import net.minecraft.client.color.item.*;import net.minecraft.client.resources.metadata.animation.*;import net.minecraft.client.renderer.texture.SpriteContents;import net.minecraft.resources.Identifier;import com.mojang.blaze3d.platform.NativeImage;import net.minecraft.world.level.GrassColor;
public class HeldMaterialOracle{
 static JsonObject json(ZipFile z,String path)throws Exception{try(var r=new InputStreamReader(z.getInputStream(z.getEntry(path)),java.nio.charset.StandardCharsets.UTF_8)){return JsonParser.parseReader(r).getAsJsonObject();}}
 public static void main(String[]a)throws Exception{
  try(var z=new ZipFile(a[0]);var o=new PrintWriter("source-held-materials.tsv");var tint=new PrintWriter("source-held-item-tints.tsv")){
   try(var im=NativeImage.read(z.getInputStream(z.getEntry("assets/minecraft/textures/colormap/grass.png")))){GrassColor.init(im.getPixels());}
   var rows=Files.readAllLines(Path.of(a[1]));var sprites=new HashMap<String,SpriteContents>();var animations=new HashMap<String,Boolean>();int q=0,transparent=0,translucent=0,animated=0,unavailable=0,tints=0;
   for(int i=0;i<rows.size();i++){var v=rows.get(i).split("\\t");if(v[0].equals("S")){
    var list=JsonParser.parseString(v[4]).getAsJsonArray();for(int n=0;n<list.size();n++){var d=list.get(n).getAsJsonObject();String kind=d.get("type").getAsString();ItemTintSource src=switch(kind){case "minecraft:constant"->new Constant(d.get("value").getAsInt());case "minecraft:grass"->GrassColorSource.MAP_CODEC.codec().parse(JsonOps.INSTANCE,d).getOrThrow();default->null;};if(src!=null){tint.printf("%s\t%d\t%s\t%08x%n",v[1],n,kind,src.calculate(null,null,null));tints++;}else{tint.printf("%s\t%d\t%s\tDEFERRED%n",v[1],n,kind);}}
    continue;
   }
   if(!v[0].equals("Q"))continue;
   float u0=Float.POSITIVE_INFINITY,v0=u0,u1=Float.NEGATIVE_INFINITY,v1=u1;
   for(int k=1;k<=4;k++){var b=rows.get(i+k).split("\\t");if(!b[0].equals("V")||!b[1].equals(v[1])||!b[2].equals(v[2]))throw new IllegalStateException("nonconsecutive quad vertex");float u=Float.parseFloat(b[7]),w=Float.parseFloat(b[8]);u0=Math.min(u0,u);v0=Math.min(v0,w);u1=Math.max(u1,u);v1=Math.max(v1,w);}
   String texture=v[6],path="assets/minecraft/textures/"+texture.replace("minecraft:","")+".png";var spr=sprites.get(texture);
   if(spr==null){var entry=z.getEntry(path);if(entry==null){o.printf("%s\t%s\t%s\tUNAVAILABLE%n",v[1],v[2],texture);unavailable++;continue;}
    var img=NativeImage.read(z.getInputStream(entry));var meta=z.getEntry(path+".mcmeta");Optional<AnimationMetadataSection> anim=Optional.empty();if(meta!=null){var j=json(z,meta.getName());if(j.has("animation"))anim=Optional.of(AnimationMetadataSection.CODEC.parse(JsonOps.INSTANCE,j.get("animation")).getOrThrow());}
    var size=anim.isPresent()?anim.get().calculateFrameSize(img.getWidth(),img.getHeight()):new FrameSize(img.getWidth(),img.getHeight());spr=new SpriteContents(Identifier.parse(texture),size,img,anim,List.of(),Optional.empty());sprites.put(texture,spr);animations.put(texture,anim.isPresent());
   }
   var t=Boolean.parseBoolean(v[10])?com.mojang.blaze3d.platform.Transparency.TRANSLUCENT:spr.computeTransparency(u0,v0,u1,v1);
   boolean an=animations.get(texture);o.printf(Locale.ROOT,"%s\t%s\t%s\t%b\t%b\t%b\t%b\t%d\t%d\t%.9g\t%.9g\t%.9g\t%.9g%n",v[1],v[2],texture,t.hasTransparent(),t.hasTranslucent(),an,Boolean.parseBoolean(v[10]),spr.width(),spr.height(),u0,v0,u1,v1);q++;if(t.hasTransparent())transparent++;if(t.hasTranslucent())translucent++;if(an)animated++;
   }
   for(var s:sprites.values())s.close();System.out.printf("source_held_material_quads=%d transparent=%d translucent=%d animated=%d unavailable=%d original_sprites=%d item_tint_values=%d%n",q,transparent,translucent,animated,unavailable,sprites.size(),tints);
  }
 }
}
