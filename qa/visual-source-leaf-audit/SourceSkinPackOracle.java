import java.io.*;import java.nio.file.*;import java.util.*;import java.security.*;import java.awt.image.BufferedImage;import javax.imageio.ImageIO;
import net.minecraft.resources.Identifier;import net.minecraft.network.chat.Component;
import net.minecraft.server.packs.*;import net.minecraft.server.packs.repository.PackSource;import net.minecraft.server.packs.resources.*;
import net.minecraft.client.renderer.texture.TextureContents;
public class SourceSkinPackOracle {
 static final Identifier ID=Identifier.withDefaultNamespace("textures/entity/player/wide/steve.png");
 static final String R="assets/minecraft/textures/entity/player/wide/steve.png";
 static final Path OUT=Path.of("skin-pack-source-diagnostic");
 static final String BLUR="{\"texture\":{\"blur\":true,\"clamp\":false}}",CLAMP="{\"texture\":{\"blur\":false,\"clamp\":true}}",BOTH="{\"texture\":{\"blur\":true,\"clamp\":true}}";
 static String hash(byte[] b)throws Exception{return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(b));}
 static PackResources pack(String name,int w,int h,int col,String meta)throws Exception{
  Path root=OUT.resolve(name),p=root.resolve(R);Files.createDirectories(p.getParent());if(w>0){var img=new BufferedImage(w,h,BufferedImage.TYPE_INT_ARGB);for(int y=0;y<h;y++)for(int x=0;x<w;x++)img.setRGB(x,y,col);ImageIO.write(img,"PNG",p.toFile());}
  if(meta!=null)Files.writeString(Path.of(p+".mcmeta"),meta);
  return new PathPackResources(new PackLocationInfo(name,Component.literal(name),PackSource.DEFAULT,Optional.empty()),root);
 }
 static void test(PrintWriter o,String label,PackResources... packs)throws Exception {
  var rm=new FallbackResourceManager(PackType.CLIENT_RESOURCES,"minecraft");for(var p:packs)rm.push(p);
  var found=rm.getResource(ID);if(found.isEmpty()){o.println("P\t"+label+"\tMISSING");return;}
  var res=found.get();String png;try(var in=res.open()){png=hash(in.readAllBytes());}
  try(var texture=TextureContents.load(rm,ID)){var im=texture.image();o.printf("P\t%s\t%s\t%s\t%d\t%d\t%b\t%b\t%08x%n",label,res.sourcePackId(),png,im.getWidth(),im.getHeight(),texture.blur(),texture.clamp(),im.getPixel(0,0));}
  catch(Throwable e){o.printf("P\t%s\t%s\t%s\tERROR\t%s%n",label,res.sourcePackId(),png,e.getClass().getSimpleName());}
 }
 public static void main(String[] a)throws Exception{
  var low=pack("lower",64,64,0xffa01b23,BOTH);var up=pack("upper-image",128,128,0xff2280b1,null);var highmeta=pack("higher-meta",0,0,0,CLAMP);var hiblur=pack("top-meta",0,0,0,BLUR);var inval=pack("invalid-meta",0,0,0,"{\"texture\":{\"blur\":\"wrong\"}}");var badjson=pack("bad-json",0,0,0,"{not valid");var empty=pack("empty-meta",0,0,0,"{}");var overlayImg=pack("overlay-image",96,128,0x8030cc70,null);var overlayMeta=pack("overlay-meta",0,0,0,CLAMP);
  try(var o=new PrintWriter("source-skin-pack-metadata.tsv")){
   test(o,"low",low);test(o,"upper_png_no_meta",low,up);test(o,"higher_meta_only",low,highmeta);test(o,"lower_meta_excluded_higher_meta",low,up,highmeta);test(o,"top_meta_wins",low,up,highmeta,hiblur);test(o,"same_pack_overlay_png_base_meta",new OverlayedPackResources(low,List.of(overlayImg)));test(o,"same_pack_higher_overlay_metadata",new OverlayedPackResources(low,List.of(overlayImg,overlayMeta)));test(o,"same_pack_reverse_overlay_selection",new OverlayedPackResources(low,List.of(overlayMeta,overlayImg)));test(o,"invalid_section",low,inval);test(o,"invalid_json",low,badjson);test(o,"present_empty_metadata",low,empty);
  }
 }
}