import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.world.item.*;import java.io.*;
public class ShovelBarOracle{
 public static void main(String[]args)throws Exception{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=net.minecraft.world.level.storage.LevelStorageSource.createDefault(java.nio.file.Path.of(args[1])).createAccess("shovel-bars");var srv=net.minecraft.gametest.framework.GameTestServer.create(Thread.currentThread(),acc,net.minecraft.server.packs.repository.ServerPacksSource.createPackRepository(acc),java.util.Optional.empty(),false,1);var init=net.minecraft.gametest.framework.GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);
 Item[] tools={Items.WOODEN_SHOVEL,Items.STONE_SHOVEL,Items.IRON_SHOVEL,Items.GOLDEN_SHOVEL,Items.DIAMOND_SHOVEL,Items.NETHERITE_SHOVEL};
 try(PrintWriter o=new PrintWriter(args[0])){
 for(int i=0;i<tools.length;i++){var st=new ItemStack(tools[i]);int max=st.getMaxDamage();for(int d=0;d<max;d++){
 st.setDamageValue(d);o.printf("%d\t%d\t%d\t%b\t%d\t%d%n",231+i,max,d,st.isBarVisible(),st.getBarWidth(),st.getBarColor());
 }}
 }}
}


