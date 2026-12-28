import java.io.*;import java.nio.file.*;import java.util.*;import java.lang.reflect.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.core.*;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.level.block.state.properties.*;import net.minecraft.world.entity.*;import net.minecraft.world.level.material.*;import net.minecraft.world.phys.*;import net.minecraft.tags.FluidTags;import com.mojang.authlib.GameProfile;
public class SourceHostedFluidInteractionOracle{
 static final BlockPos O=new BlockPos(15,160,8);
 static void raw(ServerLevel w,BlockPos p,BlockState st){w.getChunk(p.getX()>>4,p.getZ()>>4).getSection(w.getSectionIndex(p.getY())).setBlockState(p.getX()&15,p.getY()&15,p.getZ()&15,st);}
 static BlockState water(int lvl){return Blocks.WATER.defaultBlockState().setValue(BlockStateProperties.LEVEL,lvl);}
 static BlockState lava(int lvl){return Blocks.LAVA.defaultBlockState().setValue(BlockStateProperties.LEVEL,lvl);}
 static String xyz(Vec3 v){return String.format(Locale.ROOT,"%.17g\t%.17g\t%.17g",v.x,v.y,v.z);}
 public static void main(String[]a)throws Exception{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("synthetic-hosted-fluid-interaction");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getChunk(1,0);
 var p=new ServerPlayer(srv,w,new GameProfile(new UUID(0,4242),"NativeQA"),ClientInformation.createDefault());var fld=Entity.class.getDeclaredField("fluidInteraction");fld.setAccessible(true);
 // exact supported raw source states; sensor-only controlled raw host geometry, no legal placement/survival claim.
 int[] hosts={89,90,97,16004,16002,9077,9076,5473,5463,5533,5523,291,35886,10661,35830,35872,35687,105,107,113};
 try(var out=new PrintWriter(a[0])){int id=0;out.printf("H\t%.17g\t%.17g\t%.17g\t%.17g%n",Fluids.WATER.getFlowScale(w),Fluids.LAVA.getFlowScale(w),Fluids.WATER.getDrag(),Fluids.LAVA.getDrag());
 for(int raw:hosts)for(int scene=0;scene<5;scene++)for(int pose=0;pose<3;pose++)for(int sample=0;sample<4;sample++){
 var st=Block.stateById(raw);var fs0=st.getFluidState();if(fs0.isEmpty())throw new AssertionError("dry host "+raw+" "+st);
 var m=new LinkedHashMap<BlockPos,BlockState>();for(int x=-2;x<=2;x++)for(int y=-2;y<=2;y++)for(int z=-2;z<=2;z++){var q=O.offset(x,y,z);BlockState s=y==-2?Blocks.STONE.defaultBlockState():Blocks.AIR.defaultBlockState();if(x==0&&y==0&&z==0)s=st;
 if(scene==0&&x==1&&y==0&&z==0)s=fs0.is(Fluids.LAVA)?lava(4):water(4);
 if(scene==1&&x==1&&y==-1&&z==0)s=fs0.is(Fluids.LAVA)?lava(0):water(0);
 if(scene==2){if(x==0&&y==1&&z==0)s=Blocks.STONE.defaultBlockState();if(x==1&&y==0&&z==0)s=Blocks.OAK_FENCE.defaultBlockState();}
 if(scene==3&&x==0&&y==1&&z==0)s=fs0.is(Fluids.LAVA)?lava(0):water(0);
 if(scene==4&&x==1&&y==0&&z==0)s=fs0.is(Fluids.LAVA)?water(2):lava(2);
 raw(w,q,s);m.put(q,s);}
 for(var e:m.entrySet())if(w.getBlockState(e.getKey())!=e.getValue())throw new AssertionError("raw state");
 p.setPose(pose==0?Pose.STANDING:pose==1?Pose.CROUCHING:Pose.SWIMMING);p.setYRot(0);p.setXRot(0);
 double eye=p.getEyeHeight();double px=O.getX()+(sample==0?.5:sample==1?.95:sample==2?.5:.95),py=O.getY()+(sample==0?.2:sample==1?.2:sample==2?fs0.getHeightForCamera(w,O)-eye:fs0.getHeightForCamera(w,O)-eye+1e-6),pz=O.getZ()+.5;
 p.setPos(px,py,pz);Vec3 v0=sample%2==0?Vec3.ZERO:new Vec3(.001,.01,-.001);p.setDeltaMovement(v0);
 var f=new EntityFluidInteraction();fld.set(p,f);boolean inside=f.update(p,false);f.applyCurrentsTo(p);var box=p.getFluidInteractionBox();out.printf("C\t%d\t%d\t%d\t%d\t%d\t%.17g\t%.17g\t%.17g\t%.17g\t%s\t%b\t%b\t%b\t%b\t%b\t%.17g\t%.17g\t%s%n",id,raw,scene,pose,sample,px,py,pz,p.getEyeY(),xyz(v0),inside,p.isInWater(),p.isInLava(),p.isEyeInFluid(FluidTags.WATER),p.isEyeInFluid(FluidTags.LAVA),p.getFluidHeight(FluidTags.WATER),p.getFluidHeight(FluidTags.LAVA),xyz(p.getDeltaMovement()));
 out.printf("B\t%d\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g\t%.17g%n",id,box.minX,box.minY,box.minZ,box.maxX,box.maxY,box.maxZ);
 for(var e:m.entrySet()){var fs=e.getValue().getFluidState();if(fs.isEmpty())continue;var q=e.getKey();out.printf("F\t%d\t%d\t%d\t%d\t%d\t%s\t%s\t%s\t%s%n",id,q.getX()-O.getX(),q.getY()-O.getY(),q.getZ()-O.getZ(),Block.getId(e.getValue()),BuiltInRegistries.FLUID.getKey(fs.getType()),fs.getHeight(w,q),fs.getHeightForCamera(w,q),xyz(fs.getFlow(w,q)));}
 id++;}
 out.printf("END\t%d%n",id);}
 System.exit(0);}
}
