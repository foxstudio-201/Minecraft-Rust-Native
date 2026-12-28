import com.mojang.blaze3d.platform.NativeImage;
import net.minecraft.client.renderer.texture.MipmapGenerator;
import net.minecraft.client.renderer.texture.MipmapStrategy;
import net.minecraft.resources.Identifier;
import com.google.gson.*;
import java.security.MessageDigest;
import java.util.*;
import java.util.zip.ZipFile;
import java.nio.charset.StandardCharsets;
public class StaticOpaqueMipmapOracle {
 static String sha(NativeImage i) throws Exception {
   MessageDigest d=MessageDigest.getInstance("SHA-256");
   for(int y=0;y<i.getHeight();y++)for(int x=0;x<i.getWidth();x++){
      int a=i.getPixel(x,y);d.update((byte)(a>>>16));d.update((byte)(a>>>8));d.update((byte)a);d.update((byte)(a>>>24));
   }
   return HexFormat.of().formatHex(d.digest());
 }
 static Map<Integer,Integer> hist(NativeImage i){
  var h=new TreeMap<Integer,Integer>();
  for(int y=0;y<i.getHeight();y++)for(int x=0;x<i.getWidth();x++)h.merge(i.getPixel(x,y)>>>24,1,Integer::sum);
  return h;
 }
 public static void main(String[] a)throws Exception {
   int count=0,excluded=0;
   try(var z=new ZipFile(a[0])){
     System.out.println("path\tlevel\twidth\theight\tRGBA_SHA256\talphaHistogram");
     for(var name:z.stream().map(e->e.getName()).filter(n->n.startsWith("assets/minecraft/textures/block/")&&n.endsWith(".png")).sorted().toList()){
       var metadata=z.getEntry(name+".mcmeta");
       MipmapStrategy strat=MipmapStrategy.AUTO;
       if(metadata!=null){
         JsonObject meta=JsonParser.parseString(new String(z.getInputStream(metadata).readAllBytes(),StandardCharsets.UTF_8)).getAsJsonObject();
         if(meta.has("animation")){excluded++;continue;}
         if(meta.has("texture")){
           JsonObject tx=meta.getAsJsonObject("texture");
           if(tx.has("alpha_cutoff_bias")&&tx.get("alpha_cutoff_bias").getAsFloat()!=0f){excluded++;continue;}
           if(tx.has("mipmap_strategy"))strat=MipmapStrategy.valueOf(tx.get("mipmap_strategy").getAsString().toUpperCase(Locale.ROOT));
         }
       }
       if(strat!=MipmapStrategy.MEAN && strat!=MipmapStrategy.AUTO){excluded++;continue;}
       var original=NativeImage.read(z.getInputStream(z.getEntry(name)));
       var h=hist(original);int w=original.getWidth(),height=original.getHeight();
       if(w!=height||w<16||(w&(w-1))!=0||h.size()!=1||!h.containsKey(255)){original.close();excluded++;continue;}
       System.out.printf("%s\traw\t%d\t%d\t%s\t%s%n",name,w,height,sha(original),h);
       String id=name.substring("assets/minecraft/textures/".length(),name.length()-4);
       NativeImage[] levels=MipmapGenerator.generateMipLevels(Identifier.parse("minecraft:"+id),new NativeImage[]{original},4,strat,0f,original.computeTransparency());
       for(int i=0;i<levels.length;i++){var im=levels[i];System.out.printf("%s\t%d\t%d\t%d\t%s\t%s%n",name,i,im.getWidth(),im.getHeight(),sha(im),hist(im));im.close();}
       count++;
     }
   }
   System.err.printf("source_static_opaque_mean_textures=%d levels=%d exclusions=%d%n",count,count*5,excluded);
 }
}