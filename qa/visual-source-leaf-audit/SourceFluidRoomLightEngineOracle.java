import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.core.BlockPos;
import net.minecraft.core.SectionPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.world.level.*;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.material.FluidState;
import net.minecraft.world.level.chunk.*;
import net.minecraft.world.level.lighting.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.function.BiConsumer;
class SourceFluidRoomLightEngineOracle {
 static final int MINX=-16,MINZ=-16,W=64,D=48,H=32,MINY=144;
 static final int COUNT=W*D*H;
 static String key(BlockState s){String n=BuiltInRegistries.BLOCK.getKey(s.getBlock()).toString();TreeMap<String,String> p=new TreeMap<>();s.getValues().forEach(v->p.put(v.property().getName(),v.valueName()));return p.isEmpty()?n:n+"["+String.join(",",p.entrySet().stream().map(v->v.getKey()+"="+v.getValue()).toList())+"]";}
 static boolean inside(int x,int y,int z){return x>=MINX&&x<MINX+W&&z>=MINZ&&z<MINZ+D&&y>=MINY&&y<MINY+H;}
 static int at(int x,int y,int z){return ((y-MINY)*D+z-MINZ)*W+x-MINX;}
 static class World implements BlockGetter,LightChunkGetter {
  final BlockState[] cells=new BlockState[COUNT];final Map<ChunkPos,Chunk> chunks=new LinkedHashMap<>();final LevelLightEngine engine;
  World(){Arrays.fill(cells,Blocks.AIR.defaultBlockState());for(int z=-1;z<=1;z++)for(int x=-1;x<=2;x++){Chunk c=new Chunk(this,x,z);chunks.put(new ChunkPos(x,z),c);}engine=new LevelLightEngine(this,true,true);}
  public int getHeight(){return H;} public int getMinY(){return MINY;}
  public BlockEntity getBlockEntity(BlockPos p){return null;}
  public BlockState getBlockState(BlockPos p){return get(p.getX(),p.getY(),p.getZ());}
  public FluidState getFluidState(BlockPos p){return getBlockState(p).getFluidState();}
  BlockState get(int x,int y,int z){if(y<MINY)return Blocks.BEDROCK.defaultBlockState();if(y>=MINY+H)return Blocks.AIR.defaultBlockState();return inside(x,y,z)?cells[at(x,y,z)]:Blocks.AIR.defaultBlockState();}
  public BlockGetter getLevel(){return this;}
  public LightChunk getChunkForLighting(int x,int z){return chunks.get(new ChunkPos(x,z));}
  void set(int x,int y,int z,BlockState s,boolean update){BlockState old=cells[at(x,y,z)];cells[at(x,y,z)]=s;Chunk c=(Chunk)getChunkForLighting(x>>4,z>>4);int sy=(y-MINY)>>4;boolean wasEmpty=c.count[sy]==0;c.count[sy]+=(old.isAir()?0:-1)+(s.isAir()?0:1);c.sources.update(c.local,x&15,y,z&15);if(update){if(wasEmpty!=(c.count[sy]==0))engine.updateSectionStatus(SectionPos.of(c.cx,sy+(MINY>>4),c.cz),c.count[sy]==0);engine.checkBlock(new BlockPos(x,y,z));}}
  void initialize(){for(Chunk c:chunks.values()){for(int sy=0;sy<2;sy++)engine.updateSectionStatus(SectionPos.of(c.cx,sy+(MINY>>4),c.cz),c.count[sy]==0);engine.setLightEnabled(new ChunkPos(c.cx,c.cz),true);}drain();for(Chunk c:chunks.values())engine.propagateLightSources(new ChunkPos(c.cx,c.cz));drain();}
  int drain(){int count=0;while(engine.hasLightWork()){engine.runLightUpdates();if(++count>1024)throw new IllegalStateException("Queue not drained");}return count;}
 }
 static class Chunk implements LightChunk {
  final World w;final int[] count=new int[2];final int cx,cz;final ChunkSkyLightSources sources;final BlockGetter local;
  Chunk(World w,int x,int z){this.w=w;cx=x;cz=z;sources=new ChunkSkyLightSources(w);local=new BlockGetter(){public int getHeight(){return H;}public int getMinY(){return MINY;}public BlockEntity getBlockEntity(BlockPos p){return null;}public BlockState getBlockState(BlockPos p){return w.get(cx*16+p.getX(),p.getY(),cz*16+p.getZ());}public FluidState getFluidState(BlockPos p){return getBlockState(p).getFluidState();}};}
  public int getHeight(){return H;}public int getMinY(){return MINY;}public BlockEntity getBlockEntity(BlockPos p){return null;}public BlockState getBlockState(BlockPos p){return w.getBlockState(p);}public FluidState getFluidState(BlockPos p){return getBlockState(p).getFluidState();}
  public ChunkSkyLightSources getSkyLightSources(){return sources;}
  public void findBlockLightSources(BiConsumer<BlockPos,BlockState> cb){for(int y=MINY;y<MINY+H;y++)for(int z=cz*16;z<cz*16+16;z++)for(int x=cx*16;x<cx*16+16;x++){BlockState s=w.get(x,y,z);if(s.getLightEmission()>0)cb.accept(new BlockPos(x,y,z),s);}}
 }
 public static void main(String[]a)throws Exception{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();World w=new World();var stone=Blocks.STONE.defaultBlockState();var water=Blocks.WATER.defaultBlockState();var lava=Blocks.LAVA.defaultBlockState();var air=Blocks.AIR.defaultBlockState();
 for(int x=9;x<=23;x++)for(int z=0;z<=12;z++)for(int y=160;y<=166;y++)if(x==9||x==23||z==0||z==12||y==160||y==166)w.set(x,y,z,stone,false);
 for(int x=12;x<=19;x++)for(int z=3;z<=7;z++)w.set(x,161,z,water,false);w.initialize();
 var view=(net.minecraft.client.renderer.block.BlockAndTintGetter)java.lang.reflect.Proxy.newProxyInstance(SourceFluidRoomLightEngineOracle.class.getClassLoader(),new Class[]{net.minecraft.client.renderer.block.BlockAndTintGetter.class},(o,m,args)->switch(m.getName()){case "getBlockState"->w.getBlockState((BlockPos)args[0]);case "getFluidState"->w.getFluidState((BlockPos)args[0]);case "getBrightness"->w.engine.getLayerListener((LightLayer)args[0]).getLightValue((BlockPos)args[1]);case "getMinY"->MINY;case "getHeight"->H;default->throw new UnsupportedOperationException(m.getName());});var r=new net.minecraft.client.renderer.block.FluidRenderer(null);var fn=net.minecraft.client.renderer.block.FluidRenderer.class.getDeclaredMethod("getLightCoords",net.minecraft.client.renderer.block.BlockAndTintGetter.class,BlockPos.class);fn.setAccessible(true);
 try(var out=new PrintWriter(a[1])){for(int stage=0;stage<4;stage++){if(stage==1)w.set(18,163,2,Blocks.GLOWSTONE.defaultBlockState(),true);if(stage==2){w.set(18,163,2,air,true);for(int x=12;x<=15;x++)for(int z=3;z<=7;z++)w.set(x,166,z,air,true);}if(stage==3){for(int x=12;x<=15;x++)for(int z=3;z<=7;z++)w.set(x,166,z,stone,true);for(int x=12;x<=19;x++)for(int z=3;z<=7;z++)w.set(x,161,z,lava,true);}w.drain();for(int y=160;y<=166;y++)for(int z=0;z<=12;z++)for(int x=9;x<=23;x++){var p=new BlockPos(x,y,z);var st=w.getBlockState(p);int b=w.engine.getLayerListener(LightLayer.BLOCK).getLightValue(p),sky=w.engine.getLayerListener(LightLayer.SKY).getLightValue(p);int packed=net.minecraft.util.LightCoordsUtil.getLightCoords(view,p);int top=(int)fn.invoke(r,view,p),bottom=(int)fn.invoke(r,view,p.below());out.printf("L\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d%n",stage,x,y,z,net.minecraft.world.level.block.Block.getId(st),b,sky,packed,top,bottom);}}}System.exit(0);}
}
