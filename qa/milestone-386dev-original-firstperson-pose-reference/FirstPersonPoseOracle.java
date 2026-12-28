import java.lang.reflect.*;
import java.nio.file.*;
import java.io.*;
import java.util.*;
import com.mojang.blaze3d.vertex.PoseStack;
import com.mojang.math.Axis;
import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.client.renderer.FirstPersonHandsAndItemsRenderer;
import net.minecraft.world.entity.HumanoidArm;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.item.SwingAnimationType;
import net.minecraft.world.item.component.SwingAnimation;
import org.joml.Vector3f;
public class FirstPersonPoseOracle {
  static Method method(String n,Class<?>... types)throws Exception {var m=FirstPersonHandsAndItemsRenderer.class.getDeclaredMethod(n,types);m.setAccessible(true);return m;}
  static void row(PrintWriter out,String kind,HumanoidArm arm,float equip,float swing,String mode,float partial,float remain,int duration,PoseStack pose){float[] p=new float[16];pose.last().pose().get(p);out.printf(Locale.ROOT,"%s\t%s\t%.9g\t%.9g\t%s\t%.9g\t%.9g\t%d",kind,arm,equip,swing,mode,partial,remain,duration);for(float v:p)out.printf(Locale.ROOT,"\t%.9g",v);out.println();}
  public static void main(String[] a)throws Exception {
    SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
    var r=new FirstPersonHandsAndItemsRenderer(null);
    var base=method("applyItemArmTransform",PoseStack.class,HumanoidArm.class,float.class);
    var swing=method("applyItemSwingAnimation",InteractionHand.class,float.class,PoseStack.class,LivingEntity.SwingDescription.class,int.class,HumanoidArm.class);
    var armSwing=method("applyArmSwing",PoseStack.class,float.class,float.class,float.class,SwingAnimationType.class);
    var eat=method("applyEatTransform",PoseStack.class,float.class,HumanoidArm.class,float.class,int.class);
    int counts=0;
    try(var out=new PrintWriter("source-firstperson-pose.tsv")){
      for(var arm:HumanoidArm.values())for(int ei=0;ei<=4;ei++)for(int si=0;si<=64;si++)for(var type:SwingAnimationType.values()){
        float e=ei/4f,s=si/64f,sign=arm==HumanoidArm.RIGHT?1:-1;
        var pose=new PoseStack();base.invoke(r,pose,arm,e);swing.invoke(r,InteractionHand.MAIN_HAND,s,pose,new LivingEntity.SwingDescription(InteractionHand.MAIN_HAND,new SwingAnimation(type,6),6),(int)sign,arm);row(out,"ITEM",arm,e,s,type.name(),0,0,0,pose);counts++;
        var ap=new PoseStack();armSwing.invoke(r,ap,e,s,sign,type);row(out,"ARM_PRE",arm,e,s,type.name(),0,0,0,ap);counts++;
        // Exact post-operations from submitPlayerArm original bytecode, separate source-derived row.
        ap.translate(-sign,3.6f,3.5f);ap.rotateDegrees(Axis.ZP,sign*120f);ap.rotateDegrees(Axis.XP,200f);ap.rotateDegrees(Axis.YP,sign*-135f);ap.translate(sign*5.6f,0f,0f);row(out,"ARM_FULL_DERIVED",arm,e,s,type.name(),0,0,0,ap);counts++;
      }
      for(var arm:HumanoidArm.values())for(int duration:new int[]{16,32})for(int ri=1;ri<=duration;ri++)for(float partial:new float[]{0,.25f,.5f,.75f,.999f})for(float e:new float[]{0,.5f,1}){
        var pose=new PoseStack();eat.invoke(r,pose,partial,arm,(float)ri,duration);base.invoke(r,pose,arm,e);row(out,"EAT",arm,e,0,"EAT",partial,ri,duration,pose);counts++;
      }
      // Another hand's WHACK never applies to the selected hand.
      for(var arm:HumanoidArm.values())for(float e:new float[]{0,.5f,1})for(int si=0;si<=64;si++){
        float s=si/64f;var p=new PoseStack();base.invoke(r,p,arm,e);swing.invoke(r,InteractionHand.MAIN_HAND,s,p,new LivingEntity.SwingDescription(InteractionHand.OFF_HAND,SwingAnimation.DEFAULT,6),arm==HumanoidArm.RIGHT?1:-1,arm);row(out,"ITEM_OTHER_HAND",arm,e,s,"WHACK",0,0,0,p);counts++;
      }
    }System.out.println("original_firstperson_renderer_pose_rows="+counts);
  }
}