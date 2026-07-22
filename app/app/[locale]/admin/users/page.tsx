'use client';

import { useForm } from 'react-hook-form';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Crown, Shield, Trash2, UserPlus } from 'lucide-react';
import { useTranslations } from 'next-intl';
import { adminFetch, AdminStatus } from '../../../../lib/admin';

interface AdminUser { id:string; user_id:string; email:string; is_root_admin:boolean; can_manage_admins:boolean; created_at:string }
interface AddAdminForm { email:string; isRootAdmin:boolean; canManageAdmins:boolean }

export default function AdminUsersPage(){
  const t=useTranslations('adminStudio');const client=useQueryClient();
  const status=useQuery({queryKey:['admin','status'],queryFn:()=>adminFetch<AdminStatus>('/api/admin/check')});
  const admins=useQuery({queryKey:['admin','users'],queryFn:()=>adminFetch<{admins:AdminUser[]}>('/api/admin/users'),enabled:!!(status.data?.isRootAdmin||status.data?.canManageAdmins)});
  const form=useForm<AddAdminForm>({defaultValues:{email:'',isRootAdmin:false,canManageAdmins:false}});
  const refresh=()=>Promise.all([client.invalidateQueries({queryKey:['admin','users']}),client.invalidateQueries({queryKey:['admin','overview']})]);
  const add=useMutation({mutationFn:(value:AddAdminForm)=>adminFetch('/api/admin/users',{method:'POST',body:JSON.stringify(value)}),onSuccess:()=>{form.reset();void refresh();}});
  const update=useMutation({mutationFn:({id,body}:{id:string;body:Record<string,boolean>})=>adminFetch(`/api/admin/users/${id}`,{method:'PUT',body:JSON.stringify(body)}),onSuccess:refresh});
  const remove=useMutation({mutationFn:(id:string)=>adminFetch(`/api/admin/users/${id}`,{method:'DELETE'}),onSuccess:refresh});
  const error=admins.error||add.error||update.error||remove.error;
  if(status.data&&!status.data.isRootAdmin&&!status.data.canManageAdmins)return <main className="mx-auto max-w-4xl px-4 py-12"><div className="border-4 border-black bg-red-200 p-8 font-black uppercase shadow-[7px_7px_0_0_#000]">{t('users.noPermission')}</div></main>;
  return <main className="mx-auto max-w-7xl px-4 py-10 sm:px-6"><p className="font-mono text-xs font-black uppercase tracking-[.2em]">{t('eyebrow')}</p><h1 className="mt-2 text-4xl font-black uppercase">{t('users.title')}</h1><p className="mt-3 font-semibold">{t('users.description')}</p>
  {error&&<div role="alert" className="mt-5 border-3 border-black bg-red-200 p-4 font-bold">{error.message}</div>}
  <form onSubmit={form.handleSubmit((value)=>add.mutate(value))} className="mt-8 border-4 border-black bg-violet-200 p-5 shadow-[7px_7px_0_0_#000]"><h2 className="inline-flex items-center gap-2 text-xl font-black uppercase"><UserPlus/>{t('users.add')}</h2><div className="mt-4 grid gap-4 lg:grid-cols-[1fr_auto_auto_auto]"><input type="email" placeholder="admin@example.com" {...form.register('email',{required:true})} className="border-3 border-black bg-white px-3 py-2 font-semibold"/><label className="flex items-center gap-2 border-3 border-black bg-white px-3 py-2 font-mono text-xs font-black uppercase"><input type="checkbox" {...form.register('canManageAdmins')}/>{t('users.canManage')}</label><label className="flex items-center gap-2 border-3 border-black bg-white px-3 py-2 font-mono text-xs font-black uppercase"><input type="checkbox" disabled={!status.data?.isRootAdmin} {...form.register('isRootAdmin')}/>{t('users.root')}</label><button className="border-3 border-black bg-black px-5 py-2 font-black uppercase text-white shadow-[3px_3px_0_0_#facc15]">{t('add')}</button></div></form>
  <section className="mt-9 grid gap-5 lg:grid-cols-2">{admins.data?.admins.map((admin)=><article key={admin.id} className="border-4 border-black bg-white p-5 shadow-[5px_5px_0_0_#000]"><div className="flex justify-between gap-4"><div>{admin.is_root_admin?<Crown className="size-7"/>:<Shield className="size-7"/>}<h2 className="mt-3 text-lg font-black">{admin.email}</h2><p className="font-mono text-[10px]">{admin.user_id}</p></div><button onClick={()=>{if(confirm(t('users.removeWarning')))remove.mutate(admin.id)}} aria-label={t('delete')} className="self-start border-2 border-black bg-red-200 p-2"><Trash2/></button></div><div className="mt-5 flex flex-wrap gap-3"><button disabled={!status.data?.isRootAdmin} onClick={()=>update.mutate({id:admin.id,body:{isRootAdmin:!admin.is_root_admin}})} className={`border-2 border-black px-3 py-2 font-mono text-xs font-black uppercase disabled:opacity-40 ${admin.is_root_admin?'bg-yellow-300':'bg-white'}`}>{t('users.root')}</button><button onClick={()=>update.mutate({id:admin.id,body:{canManageAdmins:!admin.can_manage_admins}})} className={`border-2 border-black px-3 py-2 font-mono text-xs font-black uppercase ${admin.can_manage_admins?'bg-violet-300':'bg-white'}`}>{t('users.canManage')}</button></div><p className="mt-4 font-mono text-[10px] font-black uppercase">{new Date(admin.created_at).toLocaleDateString()}</p></article>)}</section>
  </main>;
}
