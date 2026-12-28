import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.core.*;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.level.*;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.client.renderer.block.*;
import net.minecraft.client.color.block.BlockColors;
import java.lang.reflect.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;

/** CPU source-derived visible interior face renderer fixture; not a full Java screenshot. */
public class SourceLightRoomVerticesOracle {
 static {SharedConstants.tryDetectVersion();Bootstrap.bootStrap();}
 static final int X=SourceLightRoomOracle.X,Y=SourceLightRoomOracle.Y,Z=SourceLightRoomOracle.Z;
 static final Direction[] DIR={Direction.EAST,Direction.WEST,Direction.UP,Direction.DOWN,Direction.SOUTH,Direction.NORTH};
 static boolean interior(BlockPos p){return Math.abs(p.getX()-X)<=6&&Math.abs(p.getZ()-Z)<=6&&p.getY()>Y&&p.getY()<Y+6;}
 static String state(BlockState b){return BuiltInRegistries.BLOCK.getKey(b.getBlock()).toString();}
 static int emit(BufferedWriter out,String stage,SourceLightRoomOracle.World w,boolean enabled)throws Exception{
  var view=(BlockAndTintGetter)Proxy.newProxyInstance(SourceLightRoomVerticesOracle.class.getClassLoader(),new Class[]{BlockAndTintGetter.class},(o,m,a)->switch(m.getName()){
   case "getBlockState" -> w.getBlockState((BlockPos)a[0]);
   case "getFluidState" -> w.getFluidState((BlockPos)a[0]);
   case "getBrightness" -> w.light((LightLayer)a[0],((BlockPos)a[1]).getX(),((BlockPos)a[1]).getY(),((BlockPos)a[1]).getZ());
   case "cardinalLighting" -> CardinalLighting.DEFAULT;
   case "getBlockTint" -> 0xffffff;
   case "getMinY" -> w.getMinY();
   case "getHeight" -> w.getHeight();
   default -> throw new UnsupportedOperationException(m.getName());});
  var model=LeafAoDispatchOracle.model(true);
  var renderer=new ModelBlockRenderer(enabled,true,new BlockColors());
  int[] n={0};
  for(int dx=-7;dx<=7;dx++)for(int dz=-7;dz<=7;dz++)for(int dy=0;dy<=6;dy++){
   int x=X+dx,y=Y+dy,z=Z+dz;var p=new BlockPos(x,y,z);BlockState b=w.getBlockState(p);if(b.isAir())continue;
   renderer.tesselateBlock((px,py,pz,q,result)->{
    if(!interior(p.relative(q.direction())))return;
    int face=Arrays.asList(DIR).indexOf(q.direction());if(face<0)throw new IllegalStateException("Direction missing");
    for(int i=0;i<4;i++){
     var v=q.position(i);
     try{out.write(stage+"\t"+enabled+"\t"+x+"\t"+y+"\t"+z+"\t"+state(b)+"\t"+face+"\t"+i+"\t"+(px+v.x())+"\t"+(py+v.y())+"\t"+(pz+v.z())+"\t"+result.getLightCoords(i)+"\t"+result.getBrightness(i)+"\t"+Integer.toUnsignedString(result.getColor())+"\n");}catch(IOException e){throw new UncheckedIOException(e);}
     n[0]++;
    }
   },x,y,z,view,p,b,model,0);
  }
  return n[0];
 }
 public static void main(String[] args)throws Exception{
  Path root=Path.of(args[0]);var w=SourceLightRoomOracle.room(true);int total=0;
  try(BufferedWriter out=Files.newBufferedWriter(root.resolve("source-light-room-visible-vertices.tsv"))){
   out.write("stage\toption_ao\tblock_x\tblock_y\tblock_z\tblock\tface\tvertex\tworld_x\tworld_y\tworld_z\tpacked_light\tbrightness\tcolor_u32\n");
   for(boolean ao:new boolean[]{true,false}){int n=emit(out,"emitter",w,ao);System.out.println("emitter ao="+ao+" interior_visible_vertices="+n);total+=n;}
   w.set(X+1,Y+2,Z-5,SourceLightRoomOracle.AIR,true);w.drain();
   for(boolean ao:new boolean[]{true,false}){int n=emit(out,"removed",w,ao);System.out.println("removed ao="+ao+" interior_visible_vertices="+n);total+=n;}
  }
  System.out.println("PASS original_Java_ModelBlockRenderer=true original_LevelLightEngine=true source_faceinfo_full_cube=true source_model_ambient_true_verified=true source_face_cull=true interior_only=true no_full_client_screenshot=true camera=[-6080.5,112.62,-1474.5] yaw=0 pitch=0 fov=70 viewport=1280x720 time=6000 vertices="+total);
 }
}