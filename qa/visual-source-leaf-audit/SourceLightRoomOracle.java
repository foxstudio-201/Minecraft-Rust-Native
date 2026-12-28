import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.core.BlockPos;
import net.minecraft.core.SectionPos;
import net.minecraft.core.registries.BuiltInRegistries;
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

/** CPU original LevelLightEngine, isolated copy of q176 source_light_visual_world_proof geometry. */
public class SourceLightRoomOracle { static {SharedConstants.tryDetectVersion();Bootstrap.bootStrap();}
 static final int X=-6081,Y=110,Z=-1480;
 static final int MINX=((X>>4)-2)*16,MINZ=((Z>>4)-2)*16,W=80,D=80,MINY=96,H=48;
 static final BlockState AIR=Blocks.AIR.defaultBlockState(),STONE=Blocks.STONE.defaultBlockState(),PLANK=Blocks.OAK_PLANKS.defaultBlockState(),DIRT=Blocks.DIRT.defaultBlockState(),GLOW=Blocks.GLOWSTONE.defaultBlockState(),BEDROCK=Blocks.BEDROCK.defaultBlockState();
 static boolean inside(int x,int y,int z){return x>=MINX&&x<MINX+W&&z>=MINZ&&z<MINZ+D&&y>=MINY&&y<MINY+H;}
 static int at(int x,int y,int z){return ((y-MINY)*D+z-MINZ)*W+x-MINX;}
 static class World implements BlockGetter,LightChunkGetter {
  final BlockState[] cells=new BlockState[W*D*H];
  final Map<ChunkPos,Chunk> chunks=new LinkedHashMap<>();
  final LevelLightEngine engine;
  World(){Arrays.fill(cells,AIR);for(int z=MINZ>>4;z<(MINZ+D)>>4;z++)for(int x=MINX>>4;x<(MINX+W)>>4;x++)chunks.put(new ChunkPos(x,z),new Chunk(this,x,z));engine=new LevelLightEngine(this,true,true);}
  public int getHeight(){return H;}public int getMinY(){return MINY;}
  public BlockEntity getBlockEntity(BlockPos p){return null;}
  public BlockState getBlockState(BlockPos p){return get(p.getX(),p.getY(),p.getZ());}
  public FluidState getFluidState(BlockPos p){return getBlockState(p).getFluidState();}
  BlockState get(int x,int y,int z){if(y<MINY)return BEDROCK;if(y>=MINY+H)return AIR;return inside(x,y,z)?cells[at(x,y,z)]:BEDROCK;}
  public BlockGetter getLevel(){return this;}
  public LightChunk getChunkForLighting(int x,int z){return chunks.get(new ChunkPos(x,z));}
  void set(int x,int y,int z,BlockState s,boolean update){
   BlockState old=cells[at(x,y,z)]; cells[at(x,y,z)]=s;Chunk c=(Chunk)getChunkForLighting(x>>4,z>>4);int sy=(y-MINY)>>4;boolean wasEmpty=c.count[sy]==0;
   c.count[sy]+=(old.isAir()?0:-1)+(s.isAir()?0:1);c.sources.update(c.local,x&15,y,z&15);
   if(update){if(wasEmpty!=(c.count[sy]==0))engine.updateSectionStatus(SectionPos.of(c.cx,sy+(MINY>>4),c.cz),c.count[sy]==0);engine.checkBlock(new BlockPos(x,y,z));}
  }
  void initialize(){for(Chunk c:chunks.values()){for(int sy=0;sy<H/16;sy++)engine.updateSectionStatus(SectionPos.of(c.cx,sy+(MINY>>4),c.cz),c.count[sy]==0);engine.setLightEnabled(new ChunkPos(c.cx,c.cz),true);}drain();for(Chunk c:chunks.values())engine.propagateLightSources(new ChunkPos(c.cx,c.cz));drain();}
  int drain(){int count=0;while(engine.hasLightWork()){engine.runLightUpdates();if(++count>1024)throw new IllegalStateException("Queue not drained");}return count;}
  int light(LightLayer l,int x,int y,int z){return engine.getLayerListener(l).getLightValue(new BlockPos(x,y,z));}
 }
 static class Chunk implements LightChunk {
  final World w;final int[] count=new int[H/16];final int cx,cz;final ChunkSkyLightSources sources;final BlockGetter local;
  Chunk(World w,int x,int z){this.w=w;cx=x;cz=z;sources=new ChunkSkyLightSources(w);local=new BlockGetter(){public int getHeight(){return H;}public int getMinY(){return MINY;}public BlockEntity getBlockEntity(BlockPos p){return null;}public BlockState getBlockState(BlockPos p){return w.get(cx*16+p.getX(),p.getY(),cz*16+p.getZ());}public FluidState getFluidState(BlockPos p){return getBlockState(p).getFluidState();}};}
  public int getHeight(){return H;}public int getMinY(){return MINY;}public BlockEntity getBlockEntity(BlockPos p){return null;}public BlockState getBlockState(BlockPos p){return w.getBlockState(p);}public FluidState getFluidState(BlockPos p){return w.getFluidState(p);}
  public ChunkSkyLightSources getSkyLightSources(){return sources;}
  public void findBlockLightSources(BiConsumer<BlockPos,BlockState> cb){for(int y=MINY;y<MINY+H;y++)for(int z=cz*16;z<cz*16+16;z++)for(int x=cx*16;x<cx*16+16;x++){BlockState s=w.get(x,y,z);if(s.getLightEmission()>0)cb.accept(new BlockPos(x,y,z),s);}}
 }
 static World room(boolean emitter){
  var w=new World();
  for(int dx=-7;dx<=7;dx++)for(int dz=-7;dz<=7;dz++)for(int dy=0;dy<=6;dy++){
   boolean wall=Math.abs(dx)==7||Math.abs(dz)==7||dy==0||dy==6;
   BlockState b=wall?(dx<0?STONE:dx>2?PLANK:DIRT):AIR;
   w.set(X+dx,Y+dy,Z+dz,b,false);
  }
  for(int dy=1;dy<=3;dy++){w.set(X-3,Y+dy,Z-2,STONE,false);w.set(X+3,Y+dy,Z-2,PLANK,false);}
  if(emitter)w.set(X+1,Y+2,Z-5,GLOW,false);
  w.initialize();return w;
 }
 static String seam(World w){var a=new ArrayList<String>();for(int dx=-5;dx<=6;dx++)a.add("("+dx+", ("+w.light(LightLayer.BLOCK,X+dx,Y+2,Z-5)+", "+w.light(LightLayer.SKY,X+dx,Y+2,Z-5)+"))");return a.toString();}
 static void dump(BufferedWriter out,String stage,World w)throws Exception{
  for(int dx=-6;dx<=6;dx++)for(int dz=-6;dz<=6;dz++)for(int dy=1;dy<=5;dy++){
   int x=X+dx,y=Y+dy,z=Z+dz;
   out.write(stage+"\t"+x+"\t"+y+"\t"+z+"\t"+BuiltInRegistries.BLOCK.getKey(w.get(x,y,z).getBlock())+"\t"+w.light(LightLayer.BLOCK,x,y,z)+"\t"+w.light(LightLayer.SKY,x,y,z)+"\n");
  }
 }
 public static void main(String[] args)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
  Path q=Path.of(args[0]);World w=room(true);
  try(BufferedWriter out=Files.newBufferedWriter(q.resolve("source-light-room-interior.tsv"))){
   out.write("stage\tx\ty\tz\tblock\tblock_light\tsky_light\n");
   dump(out,"emitter",w);System.out.println("emitter seam_values="+seam(w));
   if(w.light(LightLayer.BLOCK,X+1,Y+2,Z-5)!=15)throw new IllegalStateException("Emitter not initialized");
   w.set(X+1,Y+2,Z-5,AIR,true);w.drain();dump(out,"removed",w);System.out.println("removed seam_values="+seam(w));
   World reopened=room(false);dump(out,"rebuild",reopened);System.out.println("rebuild seam_values="+seam(reopened));
   for(int dx=-6;dx<=6;dx++)for(int dz=-6;dz<=6;dz++)for(int dy=1;dy<=5;dy++){
    int x=X+dx,y=Y+dy,z=Z+dz;
    for(LightLayer l:LightLayer.values())if(w.light(l,x,y,z)!=reopened.light(l,x,y,z))throw new IllegalStateException("Retained light mismatch");
    if(w.light(LightLayer.BLOCK,x,y,z)!=0||w.light(LightLayer.SKY,x,y,z)!=0)throw new IllegalStateException("Nonzero after enclosed emitter removal at "+x+","+y+","+z);
   }
  }
  System.out.println("PASS interior_cells=845 stages=3 source_engine=true exact_shell=true source_light_removed_rebuild_exact=true external_surroundings_air_fixture_not_seed_terrain");
 }
}