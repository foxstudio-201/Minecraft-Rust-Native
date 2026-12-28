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
class NegativeRedstoneLightOracle {
 static final int MINX=-16,MINZ=-16,W=64,D=48,H=32,MINY=-32;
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
  BlockState get(int x,int y,int z){if(y<MINY)return Blocks.BEDROCK.defaultBlockState();if(y>=MINY+H)return Blocks.AIR.defaultBlockState();return inside(x,y,z)?cells[at(x,y,z)]:Blocks.BEDROCK.defaultBlockState();}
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
 static void dump(DataOutputStream o,World w,Map<String,Integer> ids,int stage)throws Exception{
  o.writeInt(stage);for(BlockState s:w.cells){Integer id=ids.get(key(s));if(id==null)throw new IllegalStateException(key(s));o.writeShort(id);}
  for(LightLayer layer:new LightLayer[]{LightLayer.BLOCK,LightLayer.SKY}){var reader=w.engine.getLayerListener(layer);for(int y=MINY;y<MINY+H;y++)for(int z=0;z<16;z++)for(int x=0;x<32;x++)o.writeByte(reader.getLightValue(new BlockPos(x,y,z)));for(int cx=0;cx<2;cx++)for(int sy=0;sy<2;sy++){DataLayer data=reader.getDataLayerData(SectionPos.of(cx,sy+(MINY>>4),0));if(data==null){o.writeByte(0);o.write(new byte[2048]);}else{o.writeByte(1);o.write(data.getData());}}}
 }
 public static void main(String[] args)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();Path qa=Path.of(args[0]);
 World w=new World();var stone=Blocks.STONE.defaultBlockState();var ore=Blocks.REDSTONE_ORE.defaultBlockState();
 for(int z=MINZ;z<MINZ+D;z++)for(int x=MINX;x<MINX+W;x++)for(int y=MINY;y<0;y++)w.set(x,y,z,stone,false);
 for(int x=12;x<=19;x++)for(int z=5;z<=11;z++)for(int y=-19;y<=-13;y++)w.set(x,y,z,Blocks.AIR.defaultBlockState(),false);
 w.set(15,-16,8,ore,false);w.initialize();
 try(PrintWriter out=new PrintWriter(qa.resolve("source-negative-redstone-light.tsv").toFile())){
  for(int i=0;i<3;i++){
   if(i==1){w.set(15,-16,8,ore.setValue(net.minecraft.world.level.block.RedStoneOreBlock.LIT,true),true);w.drain();}
   if(i==2){w.set(15,-16,8,ore,true);w.drain();}
   var layer=w.engine.getLayerListener(LightLayer.BLOCK);
   for(int x=12;x<=19;x++)for(int z=5;z<=11;z++)for(int y=-19;y<=-13;y++)out.printf("%d\t%d\t%d\t%d\t%d%n",i,x,y,z,layer.getLightValue(new BlockPos(x,y,z)));
  }
 }
 }
}
