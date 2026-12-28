import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import net.minecraft.server.level.*;import net.minecraft.world.item.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.resources.Identifier;import com.mojang.authlib.GameProfile;import net.minecraft.client.renderer.entity.state.ItemClusterRenderState;import java.nio.file.*;import java.util.*;import java.io.*;
public class IceMiningOracle {
 public static void main(String[] a){try{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[0])).createAccess("ice-mining");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);var p=new ServerPlayer(srv,w,new GameProfile(UUID.fromString("00000000-0000-0000-0000-000000000001"),"Fixture"),ClientInformation.createDefault());var pos=new BlockPos(4,101,4);
 Item[] tools={Items.AIR,Items.WOODEN_PICKAXE,Items.STONE_PICKAXE,Items.IRON_PICKAXE,Items.WOODEN_SHOVEL,Items.STONE_SHOVEL,Items.IRON_SHOVEL,Items.WOODEN_HOE,Items.GOLDEN_SHOVEL,Items.DIAMOND_SHOVEL,Items.NETHERITE_SHOVEL};
 List<BlockState> states=new ArrayList<>();
 for(int n=1;n<=8;n++)states.add(Blocks.SNOW.defaultBlockState().setValue(net.minecraft.world.level.block.state.properties.BlockStateProperties.LAYERS,n));
 for(var f:new Direction[]{Direction.NORTH,Direction.EAST,Direction.SOUTH,Direction.WEST,Direction.UP,Direction.DOWN})for(boolean wet:new boolean[]{false,true})states.add(Blocks.ICE_CRYSTAL.defaultBlockState().setValue(net.minecraft.world.level.block.state.properties.BlockStateProperties.FACING,f).setValue(net.minecraft.world.level.block.state.properties.BlockStateProperties.WATERLOGGED,wet));
 try(var out=new PrintWriter(a[1])){
 int id=161;for(var st:states){
 out.printf("H\t%d\t%.9g\t%b\t%d%n",id,st.getDestroySpeed(w,pos),st.requiresCorrectToolForDrops(),st.getLightEmission());
 for(int j=0;j<tools.length;j++){ItemStack held=new ItemStack(tools[j]);boolean ok=!st.requiresCorrectToolForDrops()||held.isCorrectToolForDrops(st);var d=ok?Block.getDrops(st,w,pos,null,p,held):List.<ItemStack>of();out.printf("T\t%d\t%d\t%.9g\t%b\t%b\t%d%n",id,j,held.getDestroySpeed(st),held.isCorrectToolForDrops(st),ok,d.size());for(var drop:d)out.printf("D\t%s\t%d%n",BuiltInRegistries.ITEM.getKey(drop.getItem()).getPath(),drop.getCount());}
 id++;
 }
 for(Item item:new Item[]{Items.SNOW,Items.SNOWBALL,Items.ICE_CRYSTAL,Items.WOODEN_SHOVEL,Items.STONE_SHOVEL,Items.IRON_SHOVEL,Items.GOLDEN_SHOVEL,Items.DIAMOND_SHOVEL,Items.NETHERITE_SHOVEL}){var s=new ItemStack(item);out.printf("I\t%s\t%d\t%d\t%d%n",BuiltInRegistries.ITEM.getKey(item).getPath(),s.getMaxStackSize(),s.getMaxDamage(),ItemClusterRenderState.getSeedForItemStack(s));}
 }
 System.exit(0);}catch(Throwable e){e.printStackTrace();System.exit(1);}}
}

