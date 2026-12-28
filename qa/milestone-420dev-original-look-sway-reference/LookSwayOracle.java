import java.io.*;import java.util.*;import sun.misc.Unsafe;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.client.player.LocalPlayer;import net.minecraft.client.player.ClientInput;import net.minecraft.client.renderer.FirstPersonHandsAndItemsRenderer;import net.minecraft.client.renderer.state.level.*;import net.minecraft.client.renderer.entity.state.AvatarRenderState;import net.minecraft.util.Mth;import com.mojang.blaze3d.vertex.PoseStack;
public class LookSwayOracle{
 static class Probe extends LocalPlayer{Probe(){super(null,null,null,null,null,null,false,null,null);}protected boolean isControlledCamera(){return true;}}
 public static void main(String[]a)throws Exception{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var f=Unsafe.class.getDeclaredField("theUnsafe");f.setAccessible(true);var u=(Unsafe)f.get(null);var p=(Probe)u.allocateInstance(Probe.class);p.input=new ClientInput();
 var renderer=(FirstPersonHandsAndItemsRenderer)u.allocateInstance(FirstPersonHandsAndItemsRenderer.class);int n=0;
 try(var o=new PrintWriter("source-live-look-sway.tsv")){
  for(int c=0;c<8;c++){p.xBob=p.yBob=p.xBobO=p.yBobO=0f;float yaw=c*170f,pitch=0;for(int t=0;t<24;t++){
   float oldYaw=yaw,oldPitch=pitch;float dx=((t*13+c*7)%23-11)*7.5f,dy=((t*9+c*4)%17-8)*8.0f;yaw+=dx;pitch=Math.clamp(pitch+dy,-89f,89f);
   p.setYRot(yaw);p.setXRot(pitch);p.yRotO=oldYaw;p.xRotO=oldPitch;p.applyInput();
   for(float partial:new float[]{0,.37f,1}){
    var av=new AvatarRenderState();var state=new PlayerRenderState();state.avatarRenderState=av;
    var hand=new FirstPersonHandsAndItemsRenderState();hand.isScoping=true;hand.handRenderSelection=FirstPersonHandsAndItemsRenderState.HandRenderSelection.RENDER_BOTH_HANDS;hand.viewXRot=p.getViewXRot(partial);hand.viewYRot=p.getViewYRot(partial);hand.xBob=Mth.lerp(partial,p.xBobO,p.xBob);hand.yBob=Mth.lerp(partial,p.yBobO,p.yBob);
    var pose=new PoseStack();renderer.submitHandsWithItems(partial,pose,null,state,hand);float[] m=new float[16];pose.last().pose().get(m);
    o.printf(Locale.ROOT,"%d\t%d\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g",c,t,yaw,pitch,partial,p.xBobO,p.yBobO,p.xBob,p.yBob,hand.viewXRot,hand.viewYRot);
    for(float v:m)o.printf(Locale.ROOT,"\t%.9g",v);o.println();n++;
   }
  }}
 }
 System.out.printf("actual_LocalPlayer_applyInput_and_source_submitHandsWithItems_look_sway_rows=%d%n",n);
 }
}
