import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.resources.Identifier;import net.minecraft.client.renderer.texture.SpriteContents;import net.minecraft.client.resources.metadata.animation.FrameSize;import net.minecraft.client.resources.model.cuboid.ItemModelGenerator;import com.mojang.blaze3d.platform.NativeImage;import java.util.jar.*;import java.io.*;import java.util.*;
public class FlatOracle {
 public static void main(String[] a)throws Exception{
 SharedConstants.tryDetectVersion();
 var method=ItemModelGenerator.class.getDeclaredMethod("getSideFaces",SpriteContents.class);method.setAccessible(true);
 try(JarFile jar=new JarFile(a[0]);PrintWriter o=new PrintWriter(a[1])){
 String[] names={"bucket","water_bucket","lava_bucket","apple","bread","cooked_beef","stick","wooden_pickaxe","stone_pickaxe","raw_copper","flint","glowstone_dust","wheat_seeds","oak_sapling","wooden_hoe","wheat","copper_ingot","coal","charcoal","raw_iron","iron_ingot","iron_pickaxe"};
 for(int i=0;i<names.length;i++){var path="assets/minecraft/textures/"+(names[i].equals("oak_sapling")?"block/":"item/")+names[i]+".png";var image=NativeImage.read(jar.getInputStream(jar.getJarEntry(path)));
 try(SpriteContents sp=new SpriteContents(Identifier.parse("minecraft:item/"+names[i]),new FrameSize(image.getWidth(),image.getHeight()),image)){
 var list=(List<?>)method.invoke(null,sp);o.printf("I\t%d\t%s\t%d\t%d\t%d%n",200+i,names[i],sp.width(),sp.height(),list.size());
 for(Object f:list){var c=f.getClass();var face=c.getDeclaredMethod("facing");face.setAccessible(true);String d=face.invoke(f).toString();o.printf("F\t%s",d);for(String m:new String[]{"startX","startY","endX","endY"}){var t=c.getDeclaredMethod(m);t.setAccessible(true);o.printf("\t%d",t.invoke(f));}o.println();}
 }}
 }
 }
}








