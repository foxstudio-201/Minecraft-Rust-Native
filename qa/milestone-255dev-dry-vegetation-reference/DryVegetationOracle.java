import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.*;import net.minecraft.world.level.*;import net.minecraft.world.entity.*;import net.minecraft.world.item.*;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.tags.BlockTags;import net.minecraft.world.phys.shapes.CollisionContext;import net.minecraft.world.phys.*;import java.util.*;import java.io.*;import java.nio.file.*;
public class DryVegetationOracle{
 static int id(BlockState s){return Block.BLOCK_STATE_REGISTRY.getId(s);}
 public static void main(String[]a){try{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("source-dry-vegetation");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);var p=new BlockPos(15,111,8);
 try(var prof=new PrintWriter(a[2]);var out=new PrintWriter(a[0])){
  int count=0;for(var st:Block.BLOCK_STATE_REGISTRY){prof.printf("%d\t%s\t%b%n",id(st),st,st.is(BlockTags.SUPPORTS_DRY_VEGETATION));count++;}if(count!=37840)throw new AssertionError(count);
  for(var block:List.of(Blocks.DEAD_BUSH.defaultBlockState(),Blocks.SHORT_DRY_GRASS.defaultBlockState(),Blocks.TALL_DRY_GRASS.defaultBlockState())){
   w.setBlock(p.below(),Blocks.SAND.defaultBlockState(),2|16|32);w.setBlock(p,block,2|16|32);
   out.printf(Locale.ROOT,"I\t%d\t%s\t%d\t%s\t%.9g\t%b%n",id(block),BuiltInRegistries.BLOCK.getKey(block.getBlock()),BuiltInRegistries.ITEM.getId(block.getBlock().asItem()),block.getBlock().getClass().getSimpleName(),block.getDestroySpeed(w,p),block.isRandomlyTicking());
   for(int shape=0;shape<2;shape++){var b=shape==0?block.getShape(w,p,CollisionContext.empty()):block.getCollisionShape(w,p,CollisionContext.empty());out.printf("S\t%d\t%d\t%d",id(block),shape,b.toAabbs().size());for(var c:b.toAabbs())out.printf(Locale.ROOT,"\t%.9g,%.9g,%.9g,%.9g,%.9g,%.9g",c.minX,c.minY,c.minZ,c.maxX,c.maxY,c.maxZ);out.println();}
   for(var support:List.of(Blocks.SAND,Blocks.RED_SAND,Blocks.DIRT,Blocks.COARSE_DIRT,Blocks.GRASS_BLOCK,Blocks.PODZOL,Blocks.MYCELIUM,Blocks.ROOTED_DIRT,Blocks.TERRACOTTA,BuiltInRegistries.BLOCK.getValue(net.minecraft.resources.Identifier.parse("minecraft:red_terracotta")),Blocks.GRAVEL,Blocks.STONE,Blocks.FARMLAND,Blocks.CLAY,Blocks.MUD,Blocks.MOSS_BLOCK,Blocks.AIR,Blocks.WATER)){
    w.setBlock(p.below(),support.defaultBlockState(),2|16|32);w.setBlock(p,block,2|16|32);out.printf("P\t%d\t%d\t%b%n",id(block),id(support.defaultBlockState()),block.canSurvive(w,p));
   }
   for(int mask=0;mask<16;mask++)for(int seed=0;seed<32;seed++){
    w.setBlock(p.below(),Blocks.SAND.defaultBlockState(),2|16|32);w.setBlock(p,block,2|16|32);
    int i=0;for(var d:Direction.Plane.HORIZONTAL){var q=p.relative(d);w.setBlock(q.below(),(mask&(1<<i))!=0?Blocks.SAND.defaultBlockState():Blocks.STONE.defaultBlockState(),2|16|32);w.setBlock(q,Blocks.AIR.defaultBlockState(),2|16|32);i++;}
    long rs=seed*10007L+17;w.getRandom().setSeed(rs);var meal=new ItemStack(Items.BONE_MEAL,5);boolean ok=BoneMealItem.growCrop(meal,w,p);out.printf("G\t%d\t%d\t%d\t%b\t%d\t%d\t%d",id(block),mask,seed,ok,meal.getCount(),id(w.getBlockState(p)),w.getRandom().nextLong());for(var d:Direction.Plane.HORIZONTAL)out.printf("\t%d",id(w.getBlockState(p.relative(d))));out.println();
   }
  }
 }System.exit(0);}catch(Throwable t){t.printStackTrace();System.exit(1);}}
}
