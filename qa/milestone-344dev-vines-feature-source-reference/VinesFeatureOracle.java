import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.*;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.level.levelgen.*;import net.minecraft.core.*;import net.minecraft.core.registries.*;import net.minecraft.resources.*;import net.minecraft.data.registries.VanillaRegistries;import java.nio.file.*;import java.io.*;import java.util.*;
public class VinesFeatureOracle{
 public static void main(String[] args)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();
  var acc=LevelStorageSource.createDefault(Path.of(args[1])).createAccess("source-vines-feature");
  var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);
  var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);
  var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);var gen=w.getChunkSource().getGenerator();
  var feature=VanillaRegistries.createWorldLookup().lookupOrThrow(Registries.FEATURE).getOrThrow(ResourceKey.create(Registries.FEATURE,Identifier.withDefaultNamespace("vines"))).value();
  var support=List.of(Blocks.STONE.defaultBlockState(),Blocks.OAK_LOG.defaultBlockState(),Blocks.OAK_LEAVES.defaultBlockState(),Blocks.OAK_SLAB.defaultBlockState(),Blocks.OAK_SLAB.defaultBlockState().setValue(SlabBlock.TYPE,SlabType.TOP),Blocks.OAK_STAIRS.defaultBlockState(),Blocks.VINE.defaultBlockState().setValue(VineBlock.EAST,true));
  var face=new Direction[]{Direction.UP,Direction.NORTH,Direction.SOUTH,Direction.WEST,Direction.EAST};
  var pos=new BlockPos(15,111,8);
  try(var out=new PrintWriter(args[0])){
   for(var b:support)for(int mask=0;mask<32;mask++)for(int occupied=0;occupied<2;occupied++){
    w.setBlock(pos.below(),Blocks.STONE.defaultBlockState(),2|16|32);
    for(int i=0;i<face.length;i++)w.setBlock(pos.relative(face[i]),(mask&(1<<i))!=0?b:Blocks.AIR.defaultBlockState(),2|16|32);
    BlockState initial=occupied!=0?Blocks.SHORT_GRASS.defaultBlockState():Blocks.AIR.defaultBlockState();
    w.setBlock(pos,initial,2|16|32);
    var r=new WorldgenRandom(new XoroshiroRandomSource(-31));var control=new WorldgenRandom(new XoroshiroRandomSource(-31));
    int originalFaces=0;for(int i=0;i<face.length;i++)if(VineBlock.isAcceptableNeighbour(w,pos.relative(face[i]),face[i]))originalFaces|=1<<i;
    boolean placed=feature.place(w,gen,r,pos);long next=r.nextLong();if(next!=control.nextLong())throw new IllegalStateException("Unexpected VinesFeature RNG consumption");
    out.printf("F\t%s\t%d\t%d\t%d\t%b\t%s\t%d%n",b,mask,occupied,originalFaces,placed,w.getBlockState(pos),next);
   }
  }System.exit(0);
 }
}