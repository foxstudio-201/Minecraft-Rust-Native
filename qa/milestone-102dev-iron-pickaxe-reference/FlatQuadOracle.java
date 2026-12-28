import net.minecraft.SharedConstants;import net.minecraft.resources.Identifier;import net.minecraft.client.renderer.texture.*;import net.minecraft.client.resources.metadata.animation.FrameSize;import net.minecraft.client.resources.model.cuboid.ItemModelGenerator;import net.minecraft.client.resources.model.ModelBaker;import net.minecraft.client.resources.model.geometry.*;import net.minecraft.client.renderer.chunk.ChunkSectionLayer;import net.minecraft.client.renderer.block.dispatch.ModelState;import net.minecraft.client.model.geom.builders.UVPair;import com.mojang.blaze3d.platform.NativeImage;import org.joml.*;import java.util.jar.*;import java.io.*;
public class FlatQuadOracle {
 public static void main(String[] a)throws Exception{
 SharedConstants.tryDetectVersion();
 var method=ItemModelGenerator.class.getDeclaredMethod("bakeExtrudedSprite",QuadCollection.Builder.class,ModelBaker.Interner.class,ModelState.class,BakedQuad.MaterialInfo.class,int.class);method.setAccessible(true);
 var ctor=TextureAtlasSprite.class.getDeclaredConstructor(Identifier.class,SpriteContents.class,int.class,int.class,int.class,int.class,int.class);ctor.setAccessible(true);
 var interner=new ModelBaker.Interner(){public Vector3fc vector(Vector3fc v){return new Vector3f(v);}public BakedQuad.MaterialInfo materialInfo(BakedQuad.MaterialInfo m){return m;}};
 try(JarFile jar=new JarFile(a[0]);PrintWriter o=new PrintWriter(a[1])){
 String[] names={"bucket","water_bucket","lava_bucket","apple","bread","cooked_beef","stick","wooden_pickaxe","stone_pickaxe","raw_copper","flint","glowstone_dust","wheat_seeds","oak_sapling","wooden_hoe","wheat","copper_ingot","coal","charcoal","raw_iron","iron_ingot","iron_pickaxe"};
 for(int i=0;i<names.length;i++){var path="assets/minecraft/textures/"+(names[i].equals("oak_sapling")?"block/":"item/")+names[i]+".png";var image=NativeImage.read(jar.getInputStream(jar.getJarEntry(path)));
 try(SpriteContents sp=new SpriteContents(Identifier.parse("minecraft:item/"+names[i]),new FrameSize(image.getWidth(),image.getHeight()),image)){
 var sprite=ctor.newInstance(Identifier.parse("minecraft:textures/atlas/items.png"),sp,sp.width(),sp.height(),0,0,0);
 var material=new BakedQuad.MaterialInfo(sprite,ChunkSectionLayer.CUTOUT,null,null,null,-1,null,0);
 var builder=new QuadCollection.Builder();method.invoke(null,builder,interner,new ModelState(){},material,0);
 var quads=builder.build().getAll();o.printf("I\t%d\t%d%n",200+i,quads.size());for(BakedQuad quad:quads){o.printf("Q\t%s",quad.direction());for(int k=0;k<4;k++){var v=quad.position(k);long uv=quad.packedUV(k);o.printf("\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g",v.x(),v.y(),v.z(),UVPair.unpackU(uv),UVPair.unpackV(uv));}o.println();}
 }}
 }
 }
}








