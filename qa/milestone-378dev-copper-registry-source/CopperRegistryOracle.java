import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.LevelStorageSource;import java.nio.file.Path;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.world.level.block.*;import net.minecraft.world.item.*;import java.io.*;import java.util.*;
public class CopperRegistryOracle{
 static String key(Block b){return BuiltInRegistries.BLOCK.getKey(b).toString();}
 public static void main(String[] a)throws Exception{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("copper-registry-components");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);try(var out=new PrintWriter(a[0])){
 var honey=new ItemStack(Items.HONEYCOMB);out.printf("I\t%s\t%d\t%d\t%d%n",BuiltInRegistries.ITEM.getKey(honey.getItem()),BuiltInRegistries.ITEM.getId(honey.getItem()),honey.getMaxStackSize(),honey.getMaxDamage());
 for(Block b:BuiltInRegistries.BLOCK){if(b instanceof WeatheringCopper w){var next=WeatheringCopper.getNext(b).map(CopperRegistryOracle::key).orElse("-");var prev=WeatheringCopper.getPrevious(b).map(CopperRegistryOracle::key).orElse("-");out.printf(Locale.ROOT,"A\t%s\t%d\t%.9g\t%s\t%s\t%b%n",key(b),w.getAge().ordinal(),w.getChanceModifier(),next,prev,b.defaultBlockState().isRandomlyTicking());}}
 var wax=HoneycombItem.WAXABLES.get();var rows=new ArrayList<>(wax.entrySet());rows.sort(Comparator.comparing(e->key(e.getKey())));for(var e:rows)out.printf("W\t%s\t%s\t%s%n",key(e.getKey()),key(e.getValue()),key(HoneycombItem.WAX_OFF_BY_BLOCK.get().get(e.getValue())));
 }System.exit(0);}
}

