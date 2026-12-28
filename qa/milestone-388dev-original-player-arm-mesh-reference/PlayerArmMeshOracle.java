import java.io.*;import java.util.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;
import net.minecraft.client.model.player.PlayerModel;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.model.geom.builders.CubeDeformation;
import com.mojang.blaze3d.vertex.PoseStack;import com.mojang.blaze3d.vertex.VertexConsumer;
public class PlayerArmMeshOracle {
 static class Capture implements VertexConsumer {
  final List<float[]> a=new ArrayList<>();float[] v;
  public VertexConsumer addVertex(float x,float y,float z){v=new float[]{x,y,z,Float.NaN,Float.NaN,Float.NaN,Float.NaN,Float.NaN};a.add(v);return this;}
  public VertexConsumer setUv(float u,float w){v[6]=u;v[7]=w;return this;}public VertexConsumer setNormal(float x,float y,float z){v[3]=x;v[4]=y;v[5]=z;return this;}public VertexConsumer setColor(int r,int g,int b,int a){return this;}public VertexConsumer setColor(int c){return this;}public VertexConsumer setUv1(int u,int v){return this;}public VertexConsumer setUv2(int u,int v){return this;}public VertexConsumer setUv3(float u,float v){return this;}public VertexConsumer setLineWidth(float f){return this;}
 }
 public static void main(String[] args)throws Exception{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();int count=0;try(var out=new PrintWriter("source-player-arm-vertices.tsv")){for(boolean slim:new boolean[]{false,true})for(boolean left:new boolean[]{false,true})for(boolean sleeves:new boolean[]{false,true}){
   var model=new PlayerModel(PlayerModel.createMesh(CubeDeformation.NONE,slim).getRoot().bake(64,64),slim);
   var arm=left?model.leftArm:model.rightArm;arm.resetPose();arm.visible=true;model.leftSleeve.visible=sleeves;model.rightSleeve.visible=sleeves;model.leftArm.zRot=-.1f;model.rightArm.zRot=.1f;
   var vertices=new Capture();arm.render(new PoseStack(),vertices,0x00F000F0,0);if(vertices.a.size()!=(sleeves?48:24))throw new Error("arm vertices "+vertices.a.size());
   out.printf(Locale.ROOT,"P\t%b\t%b\t%b\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%d%n",slim,left,sleeves,arm.x,arm.y,arm.z,arm.xRot,arm.yRot,arm.zRot,vertices.a.size());
   int i=0;for(float[] v:vertices.a){out.printf("V\t%b\t%b\t%b\t%d",slim,left,sleeves,i++);for(float f:v)out.printf(Locale.ROOT,"\t%.9g",f);out.println();count++;}
 }}System.out.println("original_player_arm_vertex_rows="+count);}
}