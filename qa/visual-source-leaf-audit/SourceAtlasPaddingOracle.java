import net.minecraft.client.renderer.texture.*;
import net.minecraft.client.resources.metadata.animation.FrameSize;
import com.mojang.blaze3d.platform.NativeImage;
import net.minecraft.resources.Identifier;
import java.util.Locale;
public class SourceAtlasPaddingOracle {
 public static void main(String[] args)throws Exception{
   var ctor=TextureAtlasSprite.class.getDeclaredConstructor(Identifier.class,SpriteContents.class,int.class,int.class,int.class,int.class,int.class);
   ctor.setAccessible(true);
   System.out.println("mip\taniso_bit\tatlas_width\tatlas_height\tsprite\tsprite_w\tsprite_h\tx\ty\tpadding\tu0\tu1\tv0\tv1");
   for(int mip=0;mip<=4;mip++)for(int aniso=0;aniso<=5;aniso++){
     var st=new Stitcher<SpriteContents>(8192,8192,mip,aniso);
     int index=0;for(int size:new int[]{16,16,32}){
       var n=Identifier.parse("minecraft:qa_"+size+"_"+(index++));
       var spr=new SpriteContents(n,new FrameSize(size,size),new NativeImage(size,size,true));
       st.registerSprite(spr);
     }
     st.stitch(); final int m=mip,a=aniso;
     st.gatherSprites((s,x,y,pad)->{
       try {
         var sprite=ctor.newInstance(Identifier.parse("minecraft:qa_atlas"),s,st.getWidth(),st.getHeight(),x,y,pad);
         System.out.printf(Locale.ROOT,"%d\t%d\t%d\t%d\t%s\t%d\t%d\t%d\t%d\t%d\t%.9g\t%.9g\t%.9g\t%.9g%n",m,a,st.getWidth(),st.getHeight(),s.name(),s.width(),s.height(),x,y,pad,sprite.getU0(),sprite.getU1(),sprite.getV0(),sprite.getV1());
         sprite.close();
       }catch(Exception e){throw new RuntimeException(e);}
     });
   }
 }
}