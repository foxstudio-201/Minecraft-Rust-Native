import com.mojang.blaze3d.platform.NativeImage;
import net.minecraft.client.renderer.texture.MipmapGenerator;
import net.minecraft.client.renderer.texture.MipmapStrategy;
import net.minecraft.resources.Identifier;
import java.security.MessageDigest;
import java.util.*;
import java.util.zip.ZipFile;

public class HiveMipmapOracle {
  static String sha(NativeImage i) throws Exception {
    MessageDigest d=MessageDigest.getInstance("SHA-256");
    for(int y=0;y<i.getHeight();y++)for(int x=0;x<i.getWidth();x++){
      int a=i.getPixel(x,y); d.update((byte)(a>>>16)); d.update((byte)(a>>>8)); d.update((byte)a); d.update((byte)(a>>>24));
    }
    return HexFormat.of().formatHex(d.digest());
  }
  public static void main(String[] args) throws Exception {
    try(ZipFile jar=new ZipFile(args[0])){
      System.out.println("species\tlevel\twidth\theight\tRGBA_SHA256\talphaHistogram");
      for(String species : List.of("bee_nest_bottom","bee_nest_front","bee_nest_front_honey","bee_nest_side","bee_nest_top","beehive_end","beehive_front","beehive_front_honey","beehive_side")){
        String p="assets/minecraft/textures/block/"+species+".png";
        try(var in=jar.getInputStream(jar.getEntry(p))){
          NativeImage original=NativeImage.read(in);
          System.out.println(species+"\traw\t"+original.getWidth()+"\t"+original.getHeight()+"\t"+sha(original)+"\t"+hist(original));
          NativeImage[] levels=MipmapGenerator.generateMipLevels(Identifier.parse("minecraft:block/"+species),new NativeImage[]{original},4,MipmapStrategy.AUTO,0f,original.computeTransparency());
          for(int level=0;level<levels.length;level++){
            NativeImage im=levels[level];
            System.out.println(species+"\t"+level+"\t"+im.getWidth()+"\t"+im.getHeight()+"\t"+sha(im)+"\t"+hist(im));
            im.close();
          }
        }
      }
    }
  }
  static Map<Integer,Integer> hist(NativeImage i){
    var h=new TreeMap<Integer,Integer>();
    for(int y=0;y<i.getHeight();y++)for(int x=0;x<i.getWidth();x++)h.merge(i.getPixel(x,y)>>>24,1,Integer::sum);
    return h;
  }
}