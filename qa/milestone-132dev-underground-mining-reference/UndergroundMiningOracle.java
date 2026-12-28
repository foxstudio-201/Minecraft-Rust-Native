import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.item.*;import net.minecraft.world.level.block.*;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.resources.Identifier;import com.mojang.authlib.GameProfile;import net.minecraft.client.renderer.entity.state.ItemClusterRenderState;import java.nio.file.*;import java.util.*;import java.io.*;
public class UndergroundMiningOracle {
 public static void main(String[] a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[0])).createAccess("ore");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);var p=new ServerPlayer(srv,w,new GameProfile(UUID.fromString("00000000-0000-0000-0000-000000000001"),"Fixture"),ClientInformation.createDefault());var pos=new BlockPos(4,101,4);
 try(var out=new PrintWriter(a[1])){
 int id=157;for(var b:new Block[]{Blocks.CLAY,Blocks.MAGMA_BLOCK,Blocks.EMERALD_ORE,Blocks.DEEPSLATE_EMERALD_ORE}){
 var st=b.defaultBlockState();var wood=new ItemStack(Items.WOODEN_PICKAXE);var stone=new ItemStack(Items.STONE_PICKAXE);var iron=new ItemStack(Items.IRON_PICKAXE);
 out.printf("H\t%d\t%.9g\t%b\t%.9g\t%b\t%.9g\t%b\t%.9g\t%b\t%d\n",id,st.getDestroySpeed(w,pos),st.requiresCorrectToolForDrops(),wood.getDestroySpeed(st),wood.isCorrectToolForDrops(st),stone.getDestroySpeed(st),stone.isCorrectToolForDrops(st),iron.getDestroySpeed(st),iron.isCorrectToolForDrops(st),st.getLightEmission());
 for(int j=0;j<4;j++){ItemStack held=new ItemStack(new Item[]{Items.AIR,Items.WOODEN_PICKAXE,Items.STONE_PICKAXE,Items.IRON_PICKAXE}[j]);boolean ok=!st.requiresCorrectToolForDrops()||held.isCorrectToolForDrops(st);var d=ok?Block.getDrops(st,w,pos,null,p,held):List.<ItemStack>of();out.printf("T\t%d\t%d\t%b\t%d%n",id,j,ok,d.size());for(var drop:d)out.printf("D\t%s\t%d%n",BuiltInRegistries.ITEM.getKey(drop.getItem()).getPath(),drop.getCount());}
 var name=BuiltInRegistries.BLOCK.getKey(b).getPath();var key=Identifier.withDefaultNamespace("blocks/"+name);
 for(long seed:new long[]{0,1,-1,2641,Long.MIN_VALUE,Long.MAX_VALUE}){srv.getRandomSequences().reset(key,seed);for(int t=0;t<128;t++){var d=Block.getDrops(st,w,pos,null,p,iron);if(d.size()!=1)throw new IllegalStateException();out.printf("L\t%d\t%d\t%d\t%s\t%d\n",id,seed,t,BuiltInRegistries.ITEM.getKey(d.get(0).getItem()).getPath(),d.get(0).getCount());}}
 var stack=new ItemStack(b.asItem());out.printf("I\t%d\t%d\n",id,ItemClusterRenderState.getSeedForItemStack(stack));id++;
 }
 }
 System.exit(0);}catch(Throwable e){e.printStackTrace();System.exit(1);}}
}

