import java.io.*;import java.lang.reflect.*;import java.util.*;import java.util.zip.*;
import com.google.gson.*;import com.mojang.serialization.JsonOps;import com.mojang.blaze3d.platform.NativeImage;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.resources.Identifier;import net.minecraft.world.level.EmptyBlockGetter;import net.minecraft.world.level.block.Blocks;import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.client.resources.model.sprite.Material;import net.minecraft.client.resources.model.cuboid.FaceBakery;import net.minecraft.client.resources.model.cuboid.CuboidFace;import net.minecraft.client.renderer.texture.SpriteContents;import net.minecraft.client.renderer.texture.TextureAtlasSprite;import net.minecraft.client.resources.metadata.animation.FrameSize;
public class GlassMaterialOracle{
 public static void main(String[]args)throws Throwable{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
 var names=new ArrayList<String>();names.add("glass");names.add("tinted_glass");for(String color:new String[]{"white","orange","magenta","light_blue","yellow","lime","pink","gray","light_gray","cyan","purple","blue","brown","green","red","black"})names.add(color+"_stained_glass");
 var cons=TextureAtlasSprite.class.getDeclaredConstructor(Identifier.class,SpriteContents.class,int.class,int.class,int.class,int.class,int.class);cons.setAccessible(true);var compute=FaceBakery.class.getDeclaredMethod("computeMaterialTransparency",Material.Baked.class,CuboidFace.UVs.class);compute.setAccessible(true);
 var states=new ArrayList<BlockState>();for(String n:names)states.add(BuiltInRegistries.BLOCK.getValue(Identifier.withDefaultNamespace(n)).defaultBlockState());
 try(ZipFile jar=new ZipFile(args[1]);var out=new PrintWriter(args[0])){
 for(int i=0;i<names.size();i++){
  String n=names.get(i);var b=states.get(i);var shape=b.getCollisionShape(EmptyBlockGetter.INSTANCE,BlockPos.ZERO);var bounds=shape.bounds();
  out.printf(Locale.ROOT,"B\t%s\t%s\t%d\t%d\t%b\t%b\t%b\t%s\t%s\t%s\t%s\t%s\t%s%n",n,b.getDestroySpeed(EmptyBlockGetter.INSTANCE,BlockPos.ZERO),b.getLightDampening(),b.getLightEmission(),b.propagatesSkylightDown(),b.canOcclude(),b.getOcclusionShape().isEmpty(),bounds.minX,bounds.minY,bounds.minZ,bounds.maxX,bounds.maxY,bounds.maxZ);
  var model=JsonParser.parseReader(new InputStreamReader(jar.getInputStream(jar.getEntry("assets/minecraft/models/block/"+n+".json")))).getAsJsonObject();var material=Material.CODEC.parse(JsonOps.INSTANCE,model.getAsJsonObject("textures").get("all")).getOrThrow();
  String path="assets/minecraft/textures/"+material.sprite().getPath()+".png";
  NativeImage image=NativeImage.read(jar.getInputStream(jar.getEntry(path)));var spriteContents=new SpriteContents(material.sprite(),new FrameSize(image.getWidth(),image.getHeight()),image);var sprite=cons.newInstance(Identifier.withDefaultNamespace("textures/atlas/blocks.png"),spriteContents,image.getWidth(),image.getHeight(),0,0,0);var baked=new Material.Baked(sprite,material.forceTranslucent());
  out.printf(Locale.ROOT,"M\t%s\t%s\t%b\t%s\t%s%n",n,material.sprite(),material.forceTranslucent(),image.computeTransparency(),compute.invoke(null,baked,new CuboidFace.UVs(0f,0f,16f,16f)).toString());
  for(float u:new float[]{0f,4f,8f,12f})for(float v:new float[]{0f,4f,8f,12f})out.printf(Locale.ROOT,"U\t%s\t%s\t%s\t%s%n",n,u,v,compute.invoke(null,baked,new CuboidFace.UVs(u,v,u+4f,v+4f)));
  spriteContents.close();
 }
 var neighbors=new ArrayList<>(states);neighbors.add(Blocks.AIR.defaultBlockState());neighbors.add(Blocks.STONE.defaultBlockState());for(int i=0;i<states.size();i++)for(int j=0;j<neighbors.size();j++)for(Direction d:Direction.values()){
 out.printf(Locale.ROOT,"C\t%s\t%s\t%s\t%b%n",names.get(i),j<names.size()?names.get(j):j==names.size()?"air":"stone",d.getName(),states.get(i).skipRendering(neighbors.get(j),d));}
 }
 }
}
