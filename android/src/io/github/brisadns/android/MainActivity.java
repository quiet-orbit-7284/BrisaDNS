package io.github.brisadns.android;

import android.Manifest;
import android.app.*;
import android.content.*;
import android.content.pm.PackageManager;
import android.content.res.Configuration;
import android.graphics.*;
import android.graphics.drawable.*;
import android.net.*;
import android.os.*;
import android.provider.Settings;
import android.text.InputType;
import android.util.TypedValue;
import android.view.*;
import android.widget.*;
import java.util.concurrent.*;

public final class MainActivity extends Activity {
    private int bg,paper,ink,muted,accent,faint,border;
    private LinearLayout root,body;
    private int page;
    private TextView status,summary,line,service,testResult;
    private SharedPreferences prefs;
    private boolean dark,asking;
    private PrivateDns privateDns;
    private PhoneGrant phone;
    private AlertDialog pending;
    private TextView systemDns;
    private final Handler handler=new Handler(Looper.getMainLooper());
    private final ExecutorService tests=Executors.newSingleThreadExecutor();
    private Future<?> job;
    private int generation;
    private final Runnable ticker=new Runnable(){
        public void run(){update();handler.postDelayed(this,1600);}
    };

    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);
        prefs=State.prefs(this);
        privateDns=new PrivateDns(this);
        phone=new PhoneGrant(this,privateDns,new PhoneGrant.Screen(){
            public void refresh(){if(page==3)drawPage();}
            public void completed(String detail){
                if(!privateDns.granted())prefs.edit().putBoolean(PrivateDns.ENABLED,false).apply();
                drawPage();
                message(detail);
            }
        });
        dark=(getResources().getConfiguration().uiMode&Configuration.UI_MODE_NIGHT_MASK)==Configuration.UI_MODE_NIGHT_YES;
        bg=dark?0xff101d26:0xfff2f7f6;
        paper=dark?0xff192c37:Color.WHITE;
        ink=dark?0xfff0fbfa:0xff102d35;
        muted=dark?0xffb4cbd2:0xff49656b;
        accent=dark?0xff64efbb:0xff006f61;
        faint=dark?0xff183e3d:0xffdbf5eb;
        border=dark?0xff304754:0xffdbe8e4;
        getWindow().setStatusBarColor(bg);
        getWindow().setNavigationBarColor(paper);
        if(Build.VERSION.SDK_INT>=30) getWindow().setDecorFitsSystemWindows(false);
        root=column();root.setBackgroundColor(bg);
        if(Build.VERSION.SDK_INT>=30) root.setOnApplyWindowInsetsListener((v,in)->{
            Insets x=in.getInsets(WindowInsets.Type.systemBars()|WindowInsets.Type.displayCutout());
            v.setPadding(x.left,x.top,x.right,x.bottom);
            return in;
        });
        setContentView(root);
        page=saved==null?0:saved.getInt("page");
        drawPage();
    }
    @Override protected void onSaveInstanceState(Bundle state){
        state.putInt("page",page);super.onSaveInstanceState(state);
    }
    @Override public void onResume(){super.onResume();handler.removeCallbacks(ticker);
        boolean revoked=prefs.getBoolean(PrivateDns.ENABLED,false) && !privateDns.enabled();
        if(revoked) prefs.edit().putBoolean(PrivateDns.ENABLED,false).apply();
        phone.resume();
        if(page==2||page==3||revoked)drawPage();
        ticker.run();}
    @Override public void onPause(){
        phone.pause();
        cancelChange();
        handler.removeCallbacks(ticker);super.onPause();
    }
    @Override public void onDestroy(){
        phone.close();
        generation++;tests.shutdownNow();handler.removeCallbacksAndMessages(null);super.onDestroy();
    }
    @Override public void onBackPressed(){if(page==3)go(2);else if(page>0)go(0);else super.onBackPressed();}
    @Override protected void onNewIntent(Intent intent){super.onNewIntent(intent);go(0);}

    private int dp(int n){return Math.round(n*getResources().getDisplayMetrics().density);}
    private LinearLayout column(){LinearLayout l=new LinearLayout(this);l.setOrientation(LinearLayout.VERTICAL);return l;}
    private LinearLayout row(){LinearLayout l=new LinearLayout(this);l.setGravity(Gravity.CENTER_VERTICAL);return l;}
    private void pad(View v,int x,int y){v.setPadding(dp(x),dp(y),dp(x),dp(y));}
    private GradientDrawable shape(int color,int r,int stroke){
        GradientDrawable g=new GradientDrawable();g.setColor(color);g.setCornerRadius(dp(r));
        if(stroke!=0)g.setStroke(dp(1),stroke);return g;
    }
    private void tap(View v, Runnable run){
        v.setOnClickListener(x->run.run());v.setFocusable(true);
        TypedValue a=new TypedValue();getTheme().resolveAttribute(android.R.attr.selectableItemBackground,a,true);
        v.setForeground(getDrawable(a.resourceId));
    }
    private TextView txt(String text,int size,int color,boolean bold){
        TextView v=new TextView(this);v.setText(text);v.setTextSize(TypedValue.COMPLEX_UNIT_SP,size);
        v.setTextColor(color);v.setTypeface(Typeface.create(bold?"sans-serif-medium":"sans-serif",Typeface.NORMAL));
        v.setIncludeFontPadding(false);v.setLineSpacing(0,1.12f);return v;
    }
    private void weight(LinearLayout parent,View child){parent.addView(child,new LinearLayout.LayoutParams(0,-2,1));}
    private void gap(LinearLayout parent,int h){parent.addView(new Space(this),-1,dp(h));}
    private void space(LinearLayout parent,int w){parent.addView(new Space(this),dp(w),1);}
    private TextView action(String title,boolean primary,Runnable run) {
        TextView b=txt(title,15,primary?(dark?0xff0e302a:Color.WHITE):accent,true);
        b.setGravity(Gravity.CENTER);b.setMinHeight(dp(50));pad(b,12,12);
        b.setBackground(shape(primary?accent:faint,15,0));tap(b,run);return b;
    }
    private LinearLayout card(){
        LinearLayout v=column();v.setBackground(shape(paper,21,border));pad(v,18,17);
        body.addView(v,-1,-2);gap(body,14);return v;
    }
    private void heading(String name,String description){
        body.addView(txt(name,27,ink,true));gap(body,7);
        body.addView(txt(description,14,muted,false));gap(body,19);
    }
    private void label(LinearLayout into,String title,String note){
        into.addView(txt(title,16,ink,true));gap(into,5);
        into.addView(txt(note,14,muted,false));
    }
    private void jump(int next){page=next;drawPage();}
    private void go(int next){if(next!=page)jump(next);}
    private void drawPage(){
        cancelChange();
        systemDns=null;
        generation++;
        if(job!=null) job.cancel(true);
        root.removeAllViews();
        status=summary=service=line=testResult=null;
        LinearLayout top=row();pad(top,20,12);
        ImageView mark=new ImageView(this);mark.setImageResource(R.drawable.brisa);
        top.addView(mark,dp(34),dp(34));space(top,10);
        weight(top,txt("Brisa DNS",21,ink,true));
        TextView version=txt("0.3  BETA",11,accent,true);
        version.setLetterSpacing(.06f);version.setBackground(shape(faint,12,0));pad(version,10,6);
        top.addView(version);root.addView(top,-1,-2);
        ScrollView scroll=new ScrollView(this);scroll.setFillViewport(true);
        body=column();
        int margin=dp(18)+Math.max(0,(getResources().getDisplayMetrics().widthPixels-dp(620))/2);
        body.setPadding(margin,dp(9),margin,dp(20));
        scroll.addView(body,-1,-2);
        root.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        LinearLayout nav=row();nav.setBackgroundColor(paper);pad(nav,10,9);
        String[] titles={"Conexão","Servidores","Ajustes"};
        for(int i=0;i<3;i++){
            final int n=i;
            TextView t=txt(titles[i],14,i==page?accent:muted,true);
            t.setBackground(shape(i==page?faint:paper,16,0));t.setGravity(Gravity.CENTER);
            pad(t,2,12);t.setMinHeight(dp(48));t.setSelected(i==page);
            tap(t,()->go(n));weight(nav,t);
        }
        root.addView(nav,-1,-2);
        if(page==0)home();else if(page==1)servers();else if(page==3)phonePage();else options();
        update();
    }

    private void home(){
        LinearLayout hero=column();pad(hero,21,21);
        GradientDrawable gradient=new GradientDrawable(GradientDrawable.Orientation.TL_BR,
                new int[]{0xff103644,0xff045d56});
        gradient.setCornerRadius(dp(25));hero.setBackground(gradient);
        LinearLayout header=row();
        TextView mark=txt(State.local(this)?"DNS LOCAL":"DNS PRIVADO",12,0xff8df4ce,true);
        mark.setLetterSpacing(.12f);weight(header,mark);
        ImageView icon=new ImageView(this);icon.setImageResource(R.drawable.vento);
        header.addView(icon,dp(36),dp(36));hero.addView(header);
        gap(hero,10);status=txt("",25,Color.WHITE,true);hero.addView(status);
        gap(hero,8);summary=txt("",14,0xffdef1ef,false);hero.addView(summary);
        gap(hero,16);line=txt("",13,0xff9aecd3,true);hero.addView(line);
        body.addView(hero,-1,-2);gap(body,16);
        LinearLayout modes=row();pad(modes,4,4);modes.setBackground(shape(paper,17,border));
        for(int i=0;i<2;i++){
            final boolean local=i==1;
            TextView t=action(local?"DNS local":"Com VPN",false,()->changeMode(local));
            t.setBackground(shape(local==State.local(this)?faint:paper,13,0));
            t.setTextColor(local==State.local(this)?accent:muted);
            t.setSelected(local==State.local(this));weight(modes,t);
        }
        body.addView(modes,-1,-2);gap(body,14);
        LinearLayout server=card();
        server.addView(txt("SERVIDOR ESCOLHIDO",11,muted,true));gap(server,9);
        LinearLayout serverRow=row();LinearLayout info=column();
        label(info,Dns.NAMES[State.index(this)],State.selected(this));weight(serverRow,info);
        space(serverRow,8);
        serverRow.addView(action("Trocar",false,()->go(1)));
        server.addView(serverRow);gap(server,16);
        if(!State.local(this)) {
            if(privateDns.ready()) {
                server.addView(action("Aplicar DNS privado",true,
                    ()->applyDns(State.index(this),State.selected(this))),-1,-2);
                gap(server,10);
                systemDns=txt("",13,muted,false);
                server.addView(systemDns);
            } else {
                server.addView(action("Configurar DNS privado",true,this::configure),-1,-2);
                gap(server,10);
                server.addView(txt("Cole o endereço no Android ou ative Troca automática em Ajustes.",13,muted,false));
            }
        } else {
            server.addView(txt("O túnel local ocupa a função de VPN do Android e encaminha apenas o DNS do sistema. Não oculta o seu IP.",14,muted,false));
        }
        gap(server,12);
        service=action("",State.local(this),this::toggle);
        server.addView(service,-1,-2);
        LinearLayout check=card();label(check,"Teste do provedor","Envia uma consulta de example.com por TLS. O teste verifica o acesso ao servidor, sem comprovar o DNS de outros apps.");
        gap(check,12);check.addView(action("Testar porta 853",false,this::probe),-1,-2);
        testResult=txt("",14,muted,false);testResult.setVisibility(View.GONE);check.addView(testResult);
        gap(body,2);body.addView(txt("Bateria e início automático ficam em Ajustes.",13,muted,false));
    }
    private void update(){
        if(page!=0 || status==null) return;
        State.Snapshot s=new State.Snapshot(this);
        boolean local=State.local(this);
        boolean alive=local?LocalDns.alive:Monitor.alive;
        String info=prefs.getString(State.INFO,"");
        if(systemDns!=null) {
            boolean matches=privateDns.configured(State.selected(this));
            systemDns.setText(matches ? "DNS salvo no Android. A rede ativa pode usar outra configuração." :
                "Troca automática ligada. Escolha um provedor ou aplique o servidor desta tela.");
        }
        String title=local ? (alive?(LocalDns.failed?"Falha no DNS":"DNS local ativo"):"DNS local parado") : s.title();
        String description=local ? (alive?(LocalDns.failed ? "Não foi possível consultar o provedor. Confira a rede e o servidor." :
                "Consultas respondidas nesta sessão · "+LocalDns.answered.get()):"Autorize o túnel local para usar o servidor escolhido sem outra VPN.") : s.detail();
        status.setText(title);summary.setText(info.isEmpty()?description:info);
        line.setText((!s.connected?"Sem rede":s.vpn?"VPN detectada":"Rede padrão")+"   ·   "+
            (local?(LocalDns.https && alive?"HTTPS / 443":"TLS / 853"):alive?"Monitor ligado":"Monitor parado"));
        service.setText((alive||State.requested(this))?(local?"Desligar DNS local":"Parar monitor"):
            (local?"Ligar DNS local":"Monitorar em segundo plano"));
    }

    private void servers(){
        heading("Servidores",privateDns.ready() ?
            "Troca automática ligada. Toque no servidor para testar e aplicar o DNS privado sem trocar de VPN." :
            State.local(this) ? "Escolha o servidor do túnel local." :
            "Toque para escolher o DNS. No modo Com VPN, confirme a troca no Android.");
        for(int i=0;i<Dns.HOSTS.length;i++){
            final int index=i;
            boolean current=i==State.index(this);
            String host=State.host(this,i);
            LinearLayout c=card();pad(c,16,14);
            if(current)c.setBackground(shape(faint,21,accent));
            LinearLayout r=row();LinearLayout v=column();label(v,Dns.NAMES[i],
                host.isEmpty()?(i==Dns.NEXT?"Adicionar ID ou endereço NextDNS":"Adicionar nome do servidor TLS"):host);
            weight(r,v);space(r,8);
            r.addView(txt(current?"Escolhido":"›",current?12:25,accent,true));
            c.addView(r,-1,-2);c.setSelected(current);
            if(index>=Dns.NEXT && !host.isEmpty()){
                gap(c,8);
                c.addView(action("Editar perfil",false,()->edit(index)),-1,-2);
            }
            tap(c,()->{if(host.isEmpty()) edit(index);else select(index,host);});
        }
        body.addView(txt("Para perfis do Control D ou AdGuard, escolha Personalizado e informe o nome do servidor de DNS sobre TLS.",13,muted,false));
    }
    private void edit(int index){
        boolean next=index==Dns.NEXT;
        EditText box=new EditText(this);box.setSingleLine(true);
        box.setHint(next?"abc123 ou ID.dns.nextdns.io":"dns.exemplo.com");
        box.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_URI|InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        box.setText(State.host(this,index));box.setSelectAllOnFocus(true);
        LinearLayout wrap=column();pad(wrap,22,9);
        wrap.addView(txt(next?"Informe o ID de seis caracteres ou o endereço de DNS privado do perfil, inclusive o nome do dispositivo se desejar.":
            "Use o nome do provedor de DNS sobre TLS. Não inclua https://, IP, caminho ou porta.",14,muted,false));
        gap(wrap,10);wrap.addView(box);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle(Dns.NAMES[index]).setView(wrap)
            .setNegativeButton("Cancelar",null).setPositiveButton("Escolher",null).create();
        dialog.setOnShowListener(d->dialog.getButton(DialogInterface.BUTTON_POSITIVE).setOnClickListener(v->{
            String host=Dns.host(box.getText().toString(),next);
            if(host.isEmpty()){box.setError("Confira o nome do servidor.");return;}
            dialog.dismiss();select(index,host);
        }));
        dialog.show();
    }
    private void select(int i,String value){
        if(privateDns.ready()){applyDns(i,value);return;}
        remember(i,value);
        if(!State.local(this) && !new State.Snapshot(this).verified) configure();
    }
    private void remember(int i,String value){
        SharedPreferences.Editor editor=prefs.edit().putInt(State.INDEX,i).remove(State.INFO);
        if(i>=Dns.NEXT)editor.putString("host"+i,value);
        editor.apply();
        if(State.requested(this)) State.start(this);
        jump(0);
    }
    private void configure(){
        String host=State.selected(this);
        new AlertDialog.Builder(this).setTitle("Usar "+Dns.NAMES[State.index(this)])
            .setMessage(host+"\n\n1. Copie o nome e abra as configurações.\n2. Procure DNS privado e escolha Nome do host do provedor.\n3. Cole, salve e volte ao Brisa.\n\nSe a VPN definir outro DNS, confira as opções do próprio aplicativo de VPN. O monitor não altera essa configuração.")
            .setPositiveButton("Copiar e abrir",(d,w)->{
                ClipData clip=ClipData.newPlainText("DNS privado",host);
                PersistableBundle extras=new PersistableBundle();
                extras.putBoolean("android.content.extra.IS_SENSITIVE",true);
                clip.getDescription().setExtras(extras);
                getSystemService(ClipboardManager.class).setPrimaryClip(clip);
                if(!open(new Intent(Settings.ACTION_WIRELESS_SETTINGS)))open(new Intent(Settings.ACTION_SETTINGS));
            }).setNegativeButton("Voltar",null).show();
    }
    private void changeMode(boolean local){
        if(local==State.local(this))return;
        if(local){
            String why=State.blocked(this);
            if(!why.isEmpty()){message(why);return;}
        }
        Runnable change=()->{
            State.stop(this);prefs.edit().putBoolean(State.LOCAL,local).apply();drawPage();
        };
        if(State.requested(this)) new AlertDialog.Builder(this).setTitle("Trocar de modo?")
                .setMessage("O serviço atual do Brisa será parado. Inicie o novo modo quando quiser.")
                .setPositiveButton("Trocar",(d,w)->change.run()).setNegativeButton("Cancelar",null).show();
        else change.run();
    }
    private void toggle(){
        if(State.requested(this)||LocalDns.alive||Monitor.alive){State.stop(this);update();return;}
        requestStart();
    }
    private void requestStart(){
        if(asking)return;
        if(Build.VERSION.SDK_INT>=33 && checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS)!=PackageManager.PERMISSION_GRANTED
                && !prefs.getBoolean("asked",false)){
            prefs.edit().putBoolean("asked",true).apply();
            asking=true;requestPermissions(new String[]{Manifest.permission.POST_NOTIFICATIONS},10);return;
        }
        if(State.local(this)) {
            String block=State.blocked(this);
            if(!block.isEmpty()){message(block);return;}
            Intent consent=VpnService.prepare(this);
            if(consent!=null) {
                new AlertDialog.Builder(this).setTitle("Autorizar o DNS local")
                    .setMessage("O Android mostrará um pedido de VPN. O Brisa envia os nomes consultados ao provedor escolhido por TLS. Não use este modo junto com outra VPN. A resolução inicial do nome do provedor usa a rede do sistema.")
                    .setPositiveButton("Continuar",(d,w)->{
                        if(State.otherVpn(this)){message("Outra VPN está ativa.");return;}
                        asking=true;
                        try{startActivityForResult(consent,11);}catch(RuntimeException e){asking=false;message("A autorização não está disponível.");}
                    }).setNegativeButton("Cancelar",null).show();
                return;
            }
        }
        if(!State.start(this)) message(prefs.getString(State.INFO,"Confira as permissões."));
        update();
    }
    @Override public void onRequestPermissionsResult(int id,String[] p,int[] grants){
        super.onRequestPermissionsResult(id,p,grants);
        if(id==10){asking=false;requestStart();}
    }
    @Override protected void onActivityResult(int id,int result,Intent data){
        super.onActivityResult(id,result,data);
        if(id==11){asking=false;if(result==RESULT_OK) requestStart();else message("Autorização cancelada.");}
    }
    private void probe(){
        if(job!=null&&!job.isDone())return;
        final int version=generation;
        final String name=State.selected(this);
        final Network network=State.cm(this).getActiveNetwork();
        testResult.setVisibility(View.VISIBLE);pad(testResult,0,10);
        testResult.setText("Verificando a conexão TLS…");
        job=tests.submit(()->{
            long start=SystemClock.elapsedRealtime();
            String msg;
            try(Dns.Channel c=new Dns.Channel(name,h->State.connect(network,h))){
                if(network==null)throw new java.io.IOException();
                byte[] a=c.query(Dns.probe());
                msg=(a[3]&15)==0 ? "Resposta por TLS em "+(SystemClock.elapsedRealtime()-start)+" ms, incluindo a conexão."
                    :"TLS ativo. O provedor retornou o código DNS "+(a[3]&15)+".";
            }catch(Exception e){msg="Sem resposta válida na porta 853. Confira a rede, a VPN e o nome do servidor.";}
            final String result=msg;
            handler.post(()->{if(generation==version && testResult!=null)testResult.setText(result);});
        });
    }

    private void dnsOptions(){
        LinearLayout card=card();
        boolean granted=privateDns.granted();
        boolean managed=privateDns.managed();
        boolean enabled=privateDns.enabled();
        boolean byPhone=PhoneGrant.supported(this);
        Switch auto=new Switch(this);
        auto.setText("Troca automática");
        auto.setTextSize(16);
        auto.setTextColor(ink);
        auto.setMinHeight(dp(48));
        auto.setChecked(enabled);
        auto.setFilterTouchesWhenObscured(true);
        auto.setEnabled(!managed);
        card.addView(auto,-1,-2);
        String note=managed ? "Indisponível neste perfil ou por política do administrador." :
            !granted ? (byPhone?"Autorize pelo celular com o Shizuku ou use ADB no computador. Sem permissão, a troca é manual.":"Use ADB no computador ou continue com a troca manual.") :
            enabled ? "Em Com VPN, toque no servidor para testar e aplicar. O Brisa não inicia outro túnel." :
            "Permissão concedida. Ative para aplicar o servidor escolhido no modo Com VPN.";
        card.addView(txt(note,14,muted,false));
        auto.setOnClickListener(v->{
            auto.setChecked(enabled);
            if(enabled){
                prefs.edit().putBoolean(PrivateDns.ENABLED,false).apply();
                drawPage();
                toast("Troca desligada. O DNS atual foi mantido.");
            }else if(!privateDns.granted()) showAuthorization();
            else new AlertDialog.Builder(this).setTitle("Ativar troca automática?")
                .setMessage("Ao escolher um servidor em Com VPN, o Brisa testará o acesso por TLS e poderá mudar o DNS privado do aparelho em todas as redes. A VPN continua no controle do túnel e pode impor seu próprio DNS.\n\nA permissão do Android é ampla. O Brisa só grava o modo e o nome do DNS privado. Desligar a opção não revoga a permissão.")
                .setPositiveButton("Ativar",(d,w)->{
                    if(privateDns.granted()&&!privateDns.managed()){
                        prefs.edit().putBoolean(PrivateDns.ENABLED,true).apply();
                        drawPage();
                    }else showAuthorization();
                }).setNegativeButton("Cancelar",null).show();
        });
        if(!managed){
            gap(card,11);
            if(byPhone)card.addView(action(granted?"Permissão pelo celular":"Autorizar pelo celular",!granted,this::showAuthorization),-1,-2);
            else card.addView(action(granted?"Ver autorização ADB":"Como autorizar",false,this::adbHelp),-1,-2);
        }
        if(privateDns.saved()){
            gap(card,10);
            card.addView(action("Restaurar DNS anterior",false,this::confirmRestore),-1,-2);
        }
    }
    private void showAuthorization(){
        if(PhoneGrant.supported(this) && !privateDns.managed())go(3);
        else adbHelp();
    }

    private void phonePage(){
        PhoneGrant.Status state=phone.status();
        boolean granted=privateDns.granted();
        heading("Autorização pelo celular","Android 11 ou superior · sem computador e sem root");
        LinearLayout progress=card();
        if(granted) {
            label(progress,"Permissão concedida","Você já pode ativar a Troca automática em Ajustes. O Shizuku só é necessário para conceder ou revogar a permissão.");
            gap(progress,12);
            progress.addView(action("Voltar aos ajustes",true,()->go(2)),-1,-2);
            gap(progress,16);
        }
        switch(state) {
            case MISSING:
                label(progress,"1. Instale o Shizuku","Use a versão oficial do Shizuku para autorizar o Brisa pelo próprio aparelho. Volte aqui depois da instalação.");
                gap(progress,12);
                progress.addView(action("Baixar Shizuku",true,()->open(new Intent(Intent.ACTION_VIEW,Uri.parse("https://shizuku.rikka.app/download/")))),-1,-2);
                break;
            case STOPPED:
                label(progress,"Shizuku instalado","Inicie o Shizuku por depuração sem fio. Depois, volte ao Brisa e confira a conexão.");
                break;
            case UNTRUSTED:
                label(progress,"Assinatura não reconhecida","O aplicativo instalado tem uma assinatura diferente da versão verificada. O Brisa não solicitará acesso.");
                break;
            case WRONG_MODE:
                label(progress,"Use a depuração sem fio","Esta opção aceita o Shizuku 13 ou superior em modo de depuração. O modo root não é usado.");
                break;
            case UNSUPPORTED:
                label(progress,"Indisponível neste perfil","Use a configuração manual ou verifique as políticas do aparelho.");
                break;
            case READY:
                label(progress,"Shizuku conectado",granted ?
                    "Para retirar a permissão, restaure primeiro o DNS anterior se desejar. O Android pode fechar o Brisa ao revogar." :
                    "Confira a autorização abaixo e aceite o pedido do Shizuku. A permissão permite alterar configurações sensíveis do aparelho.");
                gap(progress,12);
                if(phone.busy())progress.addView(txt("Aguardando autorização…",15,accent,true));
                else {
                    TextView change=action(granted?"Revogar pelo celular":"Autorizar o Brisa",!granted,
                        ()->confirmPhone(!granted));
                    change.setFilterTouchesWhenObscured(true);
                    progress.addView(change,-1,-2);
                }
                break;
        }
        if(state==PhoneGrant.Status.STOPPED || state==PhoneGrant.Status.READY || state==PhoneGrant.Status.WRONG_MODE) {
            gap(progress,11);
            progress.addView(action("Abrir Shizuku",false,()->{
                Intent i=getPackageManager().getLaunchIntentForPackage(PhoneGrant.MANAGER);
                if(i==null||!open(i))message("Abra o Shizuku pela lista de aplicativos.");
            }),-1,-2);
        }
        if(!phone.busy() && state!=PhoneGrant.Status.READY){
            gap(progress,11);
            progress.addView(action("Verificar conexão",false,this::drawPage),-1,-2);
        }
        if(state!=PhoneGrant.Status.READY){
            LinearLayout steps=card();
            label(steps,"Parear por Wi-Fi","1. Conecte-se a uma rede Wi-Fi de confiança. Ative as Opções do desenvolvedor e a Depuração sem fio no Android.\n\n2. No Shizuku, permita notificações e toque em Pareamento. Nas opções de Depuração sem fio, escolha Parear dispositivo com código.\n\n3. Digite o código somente na notificação do Shizuku. Volte ao Shizuku, toque em Iniciar e retorne ao Brisa.");
            gap(steps,12);
            steps.addView(action("Opções do desenvolvedor",false,()->{
                if(!open(new Intent(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS)))
                    open(new Intent(Settings.ACTION_SETTINGS));
            }),-1,-2);
        }
        LinearLayout safety=card();
        label(safety,"Depois de autorizar","Desligue a depuração sem fio e retire o Brisa dos aplicativos autorizados no Shizuku. A permissão de configurações do Android é separada e continua válida. Para removê-la pelo celular, inicie o Shizuku de novo e use Revogar pelo celular.");
        gap(safety,12);
        safety.addView(action("Instruções do Shizuku",false,()->open(new Intent(Intent.ACTION_VIEW,Uri.parse("https://shizuku.rikka.app/guide/setup/")))),-1,-2);
        gap(safety,10);
        safety.addView(action("Usar o computador",false,this::adbHelp),-1,-2);
    }

    private void confirmPhone(boolean grant){
        AlertDialog d=new AlertDialog.Builder(this)
            .setTitle(grant?"Conceder permissão ao Brisa?":"Revogar permissão do Brisa?")
            .setMessage(grant ?
                "O Shizuku concede acesso amplo de depuração. O Brisa só o usa para pedir WRITE_SECURE_SETTINGS para si mesmo. Essa permissão é ampla e fica ativa no Android até ser retirada. O Brisa só grava o modo e o nome do DNS privado.\n\nA troca automática permanece desligada até você ativá-la." :
                "A revogação não restaura o DNS anterior. O Android poderá fechar o app. Após a revogação, desative a depuração sem fio e retire também o acesso ao Shizuku.")
            .setNegativeButton("Cancelar",null)
            .setPositiveButton(grant?"Continuar":"Revogar",(dialog,w)->phone.request(grant)).show();
        d.getButton(DialogInterface.BUTTON_POSITIVE).setFilterTouchesWhenObscured(true);
    }

    private void adbHelp(){
        boolean granted=privateDns.granted();
        String command="adb shell pm "+(granted?"revoke ":"grant ")+getPackageName()+" "+PrivateDns.PERMISSION;
        String how=granted ?
            "Se quiser voltar ao DNS anterior, restaure-o primeiro. Para retirar a permissão do Brisa, use este comando no computador autorizado. O Android pode encerrar o app." :
            "Use um computador de confiança com o Android SDK Platform-Tools. Ative a depuração USB no celular e autorize somente esse computador. Execute o comando uma vez e volte a Ajustes para ligar a troca.\n\nA permissão permite alterar configurações além do DNS. Só conceda se confiar neste APK.";
        String after="\n\nDesligue a depuração USB ao terminar. Se o Android recusar a autorização, continue usando o modo manual.";
        AlertDialog help=new AlertDialog.Builder(this).setTitle(granted?"Revogar autorização":"Autorizar pelo computador")
            .setMessage(how+"\n\n"+command+after)
            .setPositiveButton("Fechar",null)
            .setNeutralButton("Copiar comando",(d,w)->{
                getSystemService(ClipboardManager.class).setPrimaryClip(ClipData.newPlainText("Comando ADB",command));
                toast("Comando copiado.");
            }).show();
        TextView text=help.findViewById(android.R.id.message);
        if(text!=null)text.setTextIsSelectable(true);
    }
    private void confirmRestore(){
        if(State.local(this)||LocalDns.alive){message("Volte ao modo Com VPN antes de restaurar.");return;}
        if(!privateDns.granted()){showAuthorization();return;}
        new AlertDialog.Builder(this).setTitle("Restaurar o DNS anterior?")
            .setMessage("O Brisa tentará recuperar a configuração que estava no Android antes da primeira troca. O túnel da VPN não será alterado.")
            .setPositiveButton("Restaurar",(d,w)->{
                try {
                    DnsChange.Result result=privateDns.restore();
                    if(result==DnsChange.Result.OK){
                        drawPage();
                        toast("DNS anterior restaurado no Android.");
                    }else changeError(result);
                }catch(RuntimeException e){message("Não foi possível restaurar. Confira o DNS privado nas configurações do Android.");}
            }).setNegativeButton("Cancelar",null).show();
    }
    private void toast(String value){Toast.makeText(this,value,Toast.LENGTH_LONG).show();}
    private void changeError(DnsChange.Result result){
        if(result==DnsChange.Result.CONFLICT)
            message("O DNS foi alterado fora do Brisa. A operação foi interrompida para preservar a escolha mais recente.");
        else if(result==DnsChange.Result.PARTIAL)
            message("A alteração ficou incompleta. Confira o DNS privado do Android ou use Restaurar DNS anterior em Ajustes.");
        else message("O Android recusou a alteração. Confira a permissão em Ajustes ou use a configuração manual.");
    }
    private void cancelChange(){
        if(pending!=null){
            AlertDialog old=pending;
            pending=null;
            if(job!=null)job.cancel(true);
            old.dismiss();
        }
    }
    private void applyDns(int index,String host){
        if(pending!=null)return;
        if(!privateDns.ready()){message("Confira a permissão e o modo Com VPN.");return;}
        final DnsChange before;
        try{before=privateDns.read();}
        catch(RuntimeException e){message("Este Android bloqueou a leitura do DNS privado. Use o modo manual.");return;}
        if(new DnsChange(DnsChange.STRICT,host).same(before)){
            remember(index,host);
            toast("Este DNS já está salvo no Android.");
            return;
        }
        final State.Snapshot previous=new State.Snapshot(this);
        if(previous.net==null){message("Conecte-se a uma rede para testar o servidor.");return;}
        final AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Testando "+Dns.NAMES[index])
            .setMessage("Verificando o DNS por TLS na rede atual. O DNS anterior permanece em uso até o teste passar.")
            .setNegativeButton("Cancelar",(d,w)->cancelChange()).setOnCancelListener(d->cancelChange()).create();
        pending=dialog;
        dialog.show();
        if(job!=null)job.cancel(true);
        job=tests.submit(()->{
            boolean ok=false;
            try(Dns.Channel c=new Dns.Channel(host,h->State.connect(previous.net,h))){
                byte[] answer=c.query(Dns.probe());
                ok=(answer[3]&15)==0 && (answer[2]&2)==0;
            }catch(Exception ignored){}
            final boolean success=ok;
            handler.post(()->{
                if(pending!=dialog)return;
                pending=null;
                dialog.dismiss();
                State.Snapshot current=new State.Snapshot(this);
                if(!previous.net.equals(current.net) || previous.vpn!=current.vpn){
                    message("A rede ou a VPN mudou durante o teste. Tente de novo.");return;
                }
                if(!success){
                    message("Não houve resposta TLS válida na porta 853. O DNS anterior foi mantido. Verifique a rede e as opções da VPN.");return;
                }
                try{
                    DnsChange.Result result=privateDns.select(before,host);
                    if(result!=DnsChange.Result.OK){changeError(result);return;}
                }catch(RuntimeException e){
                    message("O Android impediu a troca. Confira a permissão e o DNS privado.");return;
                }
                remember(index,host);
                toast("DNS privado salvo no Android.");
            });
        });
        handler.postDelayed(()->{
            if(pending==dialog){
                cancelChange();
                message("O teste demorou demais. O DNS anterior foi mantido.");
            }
        },15000);
    }

    private void options(){
        heading("Ajustes","Configure o DNS privado, a bateria e o início do serviço.");
        dnsOptions();
        LinearLayout boot=card();
        Switch sw=new Switch(this);sw.setText("Início automático");sw.setTextSize(16);sw.setTextColor(ink);
        sw.setMinHeight(dp(48));sw.setChecked(prefs.getBoolean(State.BOOT,false));boot.addView(sw,-1,-2);
        boot.addView(txt("Retoma o último serviço ativo depois de reiniciar e desbloquear o aparelho. Se você parar o serviço, ele continuará parado.",14,muted,false));
        sw.setOnCheckedChangeListener((v,on)->{
            prefs.edit().putBoolean(State.BOOT,on).apply();
            if(on&&!State.requested(this)) new AlertDialog.Builder(this).setTitle("Iniciar agora?")
                .setMessage("Para retomar ao ligar o celular, deixe o serviço desejado ativo.")
                .setPositiveButton("Iniciar",(d,w)->{go(0);requestStart();}).setNegativeButton("Depois",null).show();
        });
        LinearLayout power=card();
        boolean exempt=getSystemService(PowerManager.class).isIgnoringBatteryOptimizations(getPackageName());
        label(power,"Bateria",exempt?"O Brisa já está isento das otimizações do Android.":"Se o sistema interromper o serviço em segundo plano, você pode solicitar o uso irrestrito. Isso pode aumentar o consumo de bateria.");
        gap(power,13);
        power.addView(action(exempt?"Gerenciar bateria":"Pedir uso irrestrito",false,()->{
            if(exempt){open(new Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS));return;}
            if(!open(new Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS,Uri.parse("package:"+getPackageName()))) &&
                !open(new Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS))) appInfo();
        }),-1,-2);
        LinearLayout alerts=card();
        label(alerts,"Notificação do serviço",getSystemService(NotificationManager.class).areNotificationsEnabled()?
            "Notificações permitidas. Use a ação da notificação para parar o serviço.":"Ative as notificações para acompanhar o status e parar o serviço pela bandeja.");
        gap(alerts,13);
        alerts.addView(action("Abrir notificações",false,()->{
            if(!open(new Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE,getPackageName())))appInfo();
        }),-1,-2);
        LinearLayout device=card();
        label(device,"Permissões do aparelho","Alguns fabricantes também exigem ativar o início automático ou remover restrições nas informações do app. Forçar parada impede o reinício até você abrir o Brisa novamente.");
        gap(device,13);device.addView(action("Informações do app",false,this::appInfo),-1,-2);
        body.addView(txt("O Brisa guarda a seleção e as preferências neste aparelho. Não registra o histórico de consultas nem envia telemetria.",13,muted,false));
    }
    private boolean open(Intent intent){try{startActivity(intent);return true;}catch(RuntimeException e){return false;}}
    private void appInfo(){open(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,Uri.parse("package:"+getPackageName())));}
    private void message(String text){new AlertDialog.Builder(this).setTitle("Brisa DNS").setMessage(text).setPositiveButton("Entendi",null).show();}
}
