import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.core.*;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.level.*;
import net.minecraft.world.level.block.*;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.client.renderer.FaceInfo;
import net.minecraft.client.renderer.block.*;
import net.minecraft.client.renderer.block.dispatch.*;
import net.minecraft.client.color.block.BlockColors;
import net.minecraft.client.resources.model.geometry.BakedQuad;
import net.minecraft.client.resources.model.sprite.Material;
import net.minecraft.util.RandomSource;
import com.mojang.blaze3d.vertex.QuadInstance;
import com.google.gson.*;
import org.joml.Vector3f;
import java.lang.reflect.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.zip.ZipFile;

public class LeafAoDispatchOracle {
 static {SharedConstants.tryDetectVersion();Bootstrap.bootStrap();}
 static final BlockState[] STATES={
  Blocks.AIR.defaultBlockState(),Blocks.STONE.defaultBlockState(),Blocks.DIRT.defaultBlockState(),Blocks.OAK_PLANKS.defaultBlockState(),
  Blocks.OAK_LEAVES.defaultBlockState(),Blocks.BIRCH_LEAVES.defaultBlockState(),Blocks.SPRUCE_LEAVES.defaultBlockState(),
  Blocks.GLOWSTONE.defaultBlockState(),Blocks.DEEPSLATE.defaultBlockState(),Blocks.GLASS.defaultBlockState(),Blocks.GRASS_BLOCK.defaultBlockState()};
 static final Direction[] DIR={Direction.EAST,Direction.WEST,Direction.UP,Direction.DOWN,Direction.SOUTH,Direction.NORTH};
 static int at(BlockPos p){return (p.getY()+2)*25+(p.getZ()+2)*5+p.getX()+2;}
 static String name(BlockState s){return BuiltInRegistries.BLOCK.getKey(s.getBlock()).toString();}
 static String normalized(String s){return s.contains(":")?s.substring(s.indexOf(":")+1):s;}
 static JsonObject json(ZipFile z,String p)throws Exception {try(var r=new InputStreamReader(z.getInputStream(z.getEntry(p)),java.nio.charset.StandardCharsets.UTF_8)){return JsonParser.parseReader(r).getAsJsonObject();}}
 static String modelId(ZipFile z,BlockState s)throws Exception{
  var bs=json(z,"assets/minecraft/blockstates/"+normalized(name(s))+".json").getAsJsonObject("variants");
  JsonElement e=bs.get("");
  if(e==null)e=bs.get("axis=y");
  if(e==null)e=bs.get("snowy=false");
  if(e==null)throw new IllegalStateException("Variant missing "+name(s));
  if(e.isJsonArray())e=e.getAsJsonArray().get(0);
  return e.getAsJsonObject().get("model").getAsString();
 }
 static boolean ao(ZipFile z,String id)throws Exception{
  for(int i=0;i<32;i++){
   var model=json(z,"assets/minecraft/models/"+normalized(id)+".json");
   if(model.has("ambientocclusion"))return model.get("ambientocclusion").getAsBoolean();
   if(!model.has("parent"))return true;
   id=model.get("parent").getAsString();
  }throw new IllegalStateException("Parent cycle");
 }
 static BakedQuad face(Direction face){
  var f=FaceInfo.fromFacing(face);
  return new BakedQuad(f.getVertexInfo(0).select(new Vector3f(0),new Vector3f(1)),f.getVertexInfo(1).select(new Vector3f(0),new Vector3f(1)),f.getVertexInfo(2).select(new Vector3f(0),new Vector3f(1)),f.getVertexInfo(3).select(new Vector3f(0),new Vector3f(1)),0,0,0,0,face,new BakedQuad.MaterialInfo(null,null,null,null,null,-1,null,0));
 }
 static BlockStateModel model(boolean aoFlag){
  var part=new BlockStateModelPart(){
   public List<BakedQuad> getQuads(Direction d){return d==null?List.of():List.of(face(d));}
   public boolean useAmbientOcclusion(){return aoFlag;}
   public Material.Baked particleMaterial(){return null;}
   public int materialFlags(){return 0;}
  };
  return new BlockStateModel(){
   public void collectParts(RandomSource r,List<BlockStateModelPart> p){p.add(part);}
   public Material.Baked particleMaterial(){return null;}
   public int materialFlags(){return 0;}
  };
 }
 public static void main(String[] args)throws Exception{
  var root=Path.of(args[0]);var random=new Random(2641);
  var ids=new int[125];var block=new int[125];var sky=new int[125];
  var view=(BlockAndTintGetter)Proxy.newProxyInstance(LeafAoDispatchOracle.class.getClassLoader(),new Class[]{BlockAndTintGetter.class},(o,m,a)->switch(m.getName()){
   case "getBlockState" -> STATES[ids[at((BlockPos)a[0])]];
   case "getFluidState" -> STATES[ids[at((BlockPos)a[0])]].getFluidState();
   case "getBrightness" -> a[0]==LightLayer.BLOCK?block[at((BlockPos)a[1])]:sky[at((BlockPos)a[1])];
   case "cardinalLighting" -> CardinalLighting.DEFAULT;
   case "getBlockTint" -> 0xffffff;
   case "getMinY" -> -64;
   case "getHeight" -> 384;
   default -> throw new UnsupportedOperationException(m.getName());});
  int rows=0,dispatchCases=0,aoCases=0,flatCases=0,flatDifferentVertices=0;
  try(var z=new ZipFile(args[1]);var profiles=Files.newBufferedWriter(root.resolve("source-full-cube-ao-models.tsv"));var cells=Files.newBufferedWriter(root.resolve("source-full-cube-ao-cells.tsv"));var out=Files.newBufferedWriter(root.resolve("source-full-cube-ao-vertices.tsv"))){
   profiles.write("block\tmodel\tmodel_ao\temission\n");
   boolean[] flags=new boolean[STATES.length];
   for(int i=1;i<STATES.length;i++){String m=modelId(z,STATES[i]);flags[i]=ao(z,m);profiles.write(name(STATES[i])+"\t"+m+"\t"+flags[i]+"\t"+STATES[i].getLightEmission()+"\n");}
   cells.write("fixture\tcenter\tx\ty\tz\tblock\tblock_light\tsky_light\temission\temissive_rendering\tpermeable\tshade\n");
   out.write("fixture\tcenter\toption_ao\tmodel_ao\tuse_ao\tface\tvertex\tx\ty\tz\tpacked_light\tbrightness\n");
   for(int t=0;t<32;t++){
    for(int i=0;i<125;i++){ids[i]=random.nextInt(STATES.length);block[i]=random.nextInt(16);sky[i]=random.nextInt(16);}
    for(int s=1;s<STATES.length;s++){
     ids[at(BlockPos.ZERO)]=s;final int species=s;final int fixture=t;
     for(int y=-2;y<=2;y++)for(int zz=-2;zz<=2;zz++)for(int x=-2;x<=2;x++){
      var p=new BlockPos(x,y,zz);int i=at(p);var state=STATES[ids[i]];
      cells.write(t+"\t"+name(STATES[s])+"\t"+x+"\t"+y+"\t"+zz+"\t"+name(state)+"\t"+block[i]+"\t"+sky[i]+"\t"+state.getLightEmission()+"\t"+state.emissiveRendering()+"\t"+state.isLightPermeable()+"\t"+state.getShadeBrightness(view,p)+"\n");
     }
     for(boolean enabled:new boolean[]{false,true}){
      boolean use=enabled&&flags[s]&&STATES[s].getLightEmission()==0;
      var renderer=new ModelBlockRenderer(enabled,false,new BlockColors());
      var direct=new BlockModelLighter();
      int[] counts={0,0};boolean modelAo=flags[s];
      renderer.tesselateBlock((px,py,pz,q,result)->{
       var expected=new QuadInstance();
       direct.prepareQuadAmbientOcclusion(view,STATES[species],BlockPos.ZERO,q,expected);
       for(int i=0;i<4;i++){
        var pos=q.position(i);
        if(use&&(result.getLightCoords(i)!=expected.getLightCoords(i)||result.getBrightness(i)!=expected.getBrightness(i)))throw new IllegalStateException("AO dispatch mismatch "+fixture+" "+name(STATES[species]));
        if(!use&&(result.getLightCoords(i)!=expected.getLightCoords(i)||result.getBrightness(i)!=expected.getBrightness(i)))counts[1]++;
        try{out.write(fixture+"\t"+name(STATES[species])+"\t"+enabled+"\t"+modelAo+"\t"+use+"\t"+Arrays.asList(DIR).indexOf(q.direction())+"\t"+i+"\t"+(int)pos.x()+"\t"+(int)pos.y()+"\t"+(int)pos.z()+"\t"+result.getLightCoords(i)+"\t"+result.getBrightness(i)+"\n");}catch(IOException e){throw new UncheckedIOException(e);}
        counts[0]++;
       }
      },0,0,0,view,BlockPos.ZERO,STATES[s],model(flags[s]),0);
      if(counts[0]!=24)throw new IllegalStateException("Expected 24 vertices, got "+counts[0]);
      rows+=counts[0];dispatchCases++;if(use)aoCases++;else{flatCases++;flatDifferentVertices+=counts[1];}
     }
    }
   }
  }
  System.out.println("PASS fixtures=32 center_types="+(STATES.length-1)+" dispatch_cases="+dispatchCases+" ao_cases="+aoCases+" flat_cases="+flatCases+" vertices="+rows+" flat_different_from_forced_ao_vertices="+flatDifferentVertices);
 }
}