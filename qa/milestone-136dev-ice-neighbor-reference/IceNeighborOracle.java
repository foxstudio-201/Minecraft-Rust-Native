import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.phys.AABB;import net.minecraft.world.entity.item.ItemEntity;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.world.level.block.state.properties.BlockStateProperties;import java.util.*;import java.io.*;import java.nio.file.*;
public class IceNeighborOracle{
 static void set(ServerLevel w,BlockPos p,BlockState s){w.setBlock(p,s,2);}
 static void clear(ServerLevel w,BlockPos p){for(int x=-2;x<=2;x++)for(int y=-2;y<=2;y++)for(int z=-2;z<=2;z++)set(w,p.offset(x,y,z),Blocks.AIR.defaultBlockState());for(var e:w.getEntitiesOfClass(ItemEntity.class,new AABB(p).inflate(4)))e.discard();}
 static void sample(PrintWriter out,ServerLevel w,BlockPos pos,BlockState state,Direction bearing,boolean supporting,BlockState changed)throws Exception{
 clear(w,pos);var support=pos.relative(bearing.getOpposite());set(w,support,Blocks.STONE.defaultBlockState());set(w,pos,state);
 var q=supporting?support:pos.relative(bearing);if(!supporting)set(w,q,Blocks.STONE.defaultBlockState());w.setBlock(q,changed,3);
 var items=w.getEntitiesOfClass(ItemEntity.class,new AABB(pos).inflate(4));TreeMap<String,Integer> drops=new TreeMap<>();
 for(var e:items){var s=e.getItem();drops.merge(BuiltInRegistries.ITEM.getKey(s.getItem()).toString(),s.getCount(),Integer::sum);}
 var st=w.getBlockState(pos);
 out.printf("%s\t%s\t%b\t%s\t%s\t%d\t%s%n",RuntimeLightProfilesOracle.name(state),bearing,supporting,RuntimeLightProfilesOracle.name(changed),RuntimeLightProfilesOracle.name(st),items.size(),drops);
 }
 public static void main(String[] a)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("ice-neighbor");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);var p=new BlockPos(8,101,8);
 try(var out=new PrintWriter(a[0])){for(int n=1;n<=8;n++){var s=Blocks.SNOW.defaultBlockState().setValue(BlockStateProperties.LAYERS,n);for(boolean sup:new boolean[]{true,false})for(var b:new Block[]{Blocks.AIR,Blocks.ICE,Blocks.SNOW_BLOCK,Blocks.STONE})sample(out,w,p,s,Direction.UP,sup,b.defaultBlockState());}
 for(var f:Direction.values())for(boolean wet:new boolean[]{false,true})for(boolean sup:new boolean[]{true,false})for(var b:new Block[]{Blocks.AIR,Blocks.ICE,Blocks.SNOW_BLOCK,Blocks.STONE}){var s=Blocks.ICE_CRYSTAL.defaultBlockState().setValue(BlockStateProperties.FACING,f).setValue(BlockStateProperties.WATERLOGGED,wet);sample(out,w,p,s,f,sup,b.defaultBlockState());}}
 System.exit(0);}
}
