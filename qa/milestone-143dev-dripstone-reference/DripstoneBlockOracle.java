import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.server.level.*;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.item.*;import net.minecraft.world.phys.shapes.*;import java.nio.file.*;import java.util.*;import java.io.*;import com.mojang.authlib.GameProfile;
public class DripstoneBlockOracle{
 public static void main(String[]a)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=net.minecraft.world.level.storage.LevelStorageSource.createDefault(Path.of(a[1])).createAccess("dripstone-native-source");var srv=net.minecraft.gametest.framework.GameTestServer.create(Thread.currentThread(),acc,net.minecraft.server.packs.repository.ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=net.minecraft.gametest.framework.GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);var p=new ServerPlayer(srv,w,new GameProfile(UUID.fromString("00000000-0000-0000-0000-000000000001"),"Fixture"),ClientInformation.createDefault());
 var pos=new BlockPos(8,101,8);var b=Blocks.DRIPSTONE_BLOCK;var s=b.defaultBlockState();
 try(var out=new PrintWriter(a[0])){
 out.printf("S\t%d\t%.9g\t%b\t%.9g\t%b\t%b\t%b%n",Block.getId(s),s.getDestroySpeed(w,pos),s.requiresCorrectToolForDrops(),b.getFriction(),s.getShape(w,pos).equals(Shapes.block()),s.getCollisionShape(w,pos).equals(Shapes.block()),s.isSolidRender());
 var it=new ItemStack(Items.DRIPSTONE_BLOCK);out.printf("I\t%d\t%d\t%d%n",BuiltInRegistries.ITEM.getId(it.getItem()),it.getMaxStackSize(),it.getMaxDamage());
 for(var item:new Item[]{Items.AIR,Items.WOODEN_PICKAXE,Items.STONE_PICKAXE,Items.IRON_PICKAXE,Items.WOODEN_SHOVEL,Items.STONE_SHOVEL,Items.IRON_SHOVEL,Items.GOLDEN_SHOVEL,Items.DIAMOND_SHOVEL,Items.NETHERITE_SHOVEL,Items.WOODEN_HOE,Items.SHEARS}){
  var held=new ItemStack(item);boolean raw=held.isCorrectToolForDrops(s),effective=raw||!s.requiresCorrectToolForDrops();var drops=effective?Block.getDrops(s,w,pos,null,p,held):List.<ItemStack>of();out.printf("T\t%s\t%.9g\t%b\t%b\t%d%n",BuiltInRegistries.ITEM.getKey(item),held.getDestroySpeed(s),raw,effective,drops.size());for(var drop:drops)out.printf("D\t%d\t%d%n",BuiltInRegistries.ITEM.getId(drop.getItem()),drop.getCount());
 }
 }System.exit(0);}
}
